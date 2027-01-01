"""Check both Cargo graphs, Rust, container pins, CI tools and every checkout."""

import json
import re
import subprocess
import sys
import tomllib
from functools import cache
from pathlib import Path

import yaml


def require(condition, message):
    if not condition:
        raise ValueError(message)


def fetch(url):
    return subprocess.check_output([
        "curl", "-q", "--proto", "=https", "--proto-redir", "=https", "-fsSL",
        "--max-time", "45", "--max-filesize", "33554432",
        "--retry", "2", "-A", "sagnir-release-gate", url,
    ])


@cache
def crate(name):
    require(re.fullmatch(r"[a-zA-Z0-9_-]+", name), "invalid crate name")
    return json.loads(fetch(f"https://crates.io/api/v1/crates/{name}"))


def check_crate(name, version, checksum):
    info = crate(name)
    latest = info["crate"]["max_stable_version"]
    require(version == latest, f"{name} pins {version}, latest stable is {latest}")
    require(re.fullmatch("[0-9a-f]{64}", checksum) and any(
        item["num"] == latest and not item["yanked"] and item["checksum"] == checksum
        for item in info["versions"]
    ), f"{name} {version} checksum or yank status mismatch")


def check_tools():
    pins = Path("scripts/install_security_tools.sh").read_text().splitlines()
    for name in ("cargo-deny", "cargo-audit"):
        prefix = name.upper().replace("-", "_")
        version, = [line.split("=", 1)[1] for line in pins if line.startswith(prefix + "_VERSION=")]
        digest, = [line.split("=", 1)[1] for line in pins if line.startswith(prefix + "_SHA256=")]
        check_crate(name, version, digest)
        installed = subprocess.check_output(["cargo", name[6:], "--version"], text=True)
        require(installed.split()[1] == version, f"install {name} {version} before release")
    # Cargo finds plugins outside PATH; CI's forced colors wrap their names.
    commands = subprocess.check_output(["cargo", "--list", "--color", "never"], text=True).splitlines()
    for name in ("cargo-fuzz", "cargo-sbom"):
        if any(line.split()[:1] == [name[6:]] for line in commands):
            check_optional_tool(name)


def check_optional_tool(name):
    latest = crate(name)["crate"]["max_stable_version"]
    installed = subprocess.check_output(["cargo", name[6:], "--version"], text=True)
    require(installed.split()[:2] == [name, latest],
            f"installed {name} must match latest stable {latest}")


def check_metadata():
    root = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]
    version = root["package"]["version"]
    require(root["package"]["license"] == "EUPL-1.2", "unexpected workspace license")
    channel = tomllib.loads(Path("rust-toolchain.toml").read_text())["toolchain"]["channel"]
    require(root["package"]["rust-version"] == channel, "workspace and toolchain must agree")
    for member in [*root["members"], "fuzz"]:
        path = Path(member) / "Cargo.toml"
        data = tomllib.loads(path.read_text())
        if member != "fuzz":
            for key in ("version", "rust-version", "license"):
                require(data["package"][key] == {"workspace": True}, f"{path} must inherit {key}")
        for table in [data, *data.get("target", {}).values()]:
            for section in ("dependencies", "dev-dependencies", "build-dependencies"):
                for name, spec in table.get(section, {}).items():
                    if isinstance(spec, dict) and "path" in spec:
                        require(spec.get("version") == version, f"{path} must pin {name} {version}")


def check_rust():
    stable = tomllib.loads(fetch("https://static.rust-lang.org/dist/channel-rust-stable.toml").decode())
    version = stable["pkg"]["rust"]["version"].split()[0]
    workspace = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]
    channel = tomllib.loads(Path("rust-toolchain.toml").read_text())["toolchain"]["channel"]
    installed = subprocess.check_output(["rustc", "--version"], text=True).split()[1]
    require(version == workspace["rust-version"] == channel == installed,
            f"workspace, toolchain and rustc must match stable {version}")
    check_images(version)


def check_images(version, verify_registry=False):
    images = []
    expected = [f"docker.io/library/rust:{version}-bookworm", "docker.io/library/debian:stable-slim"]
    for path in ("Containerfile", "containers/Containerfile.cli"):
        lines = Path(path).read_text().splitlines()
        for arg in ("RUST_VERSION", "SAGNIR_RUST_VERSION"):
            require([line for line in lines if line.startswith(f"ARG {arg}=")] == [f"ARG {arg}={version}"],
                    f"{path} must pin {arg}={version}")
        bases = [line for line in lines if re.match(r"^\s*FROM\s", line, re.I)]
        require(len(bases) == 2, f"{path} must pin both base images")
        digests = []
        for line, tag, suffix in zip(bases, expected, [" AS build", ""], strict=True):
            match = re.fullmatch(rf"FROM {re.escape(tag)}@(sha256:[a-f0-9]{{64}}){suffix}", line)
            require(match, f"{path} must pin {tag} by digest")
            digests.append(match[1])
        images.append(digests)
    require(images[0] == images[1], "container images disagree")
    if verify_registry:
        for tag, pinned in zip(expected, images[0], strict=True):
            current = subprocess.check_output([
                "skopeo", "inspect", "--no-tags", "--format", "{{.Digest}}", f"docker://{tag}",
            ], text=True, timeout=90).strip()
            require(current == pinned, f"review updated digest for {tag}: {current}")


def update_command(manifest, packages):
    command = ["cargo", "update", "--locked", "--manifest-path", str(manifest)]
    # Only on Unix does Sagnir depend on rustix. Cargo still resolves its Windows
    # bindings. Keep the highest shared line with errno instead of two unused ABIs.
    versions = {p["name"]: p["version"] for p in packages}
    if versions.get("errno") == "0.3.15" and versions.get("rustix") == "1.1.7":
        available = [v["num"] for v in crate("windows-sys")["versions"]
                     if not v["yanked"] and re.fullmatch(r"0\.61\.\d+", v["num"])]
        highest = max(available, key=lambda v: int(v.split(".")[2]))
        require(versions.get("windows-sys") == highest, f"unify windows-sys at {highest}")
        for package in packages:
            if "source" in package and package["name"] != "windows-sys":
                command.extend(["-p", package["name"]])
    return command


def check_workspace(manifest):
    packages = tomllib.loads(manifest.with_name("Cargo.lock").read_text())["package"]
    locked = {p["name"]: p for p in packages}
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--no-deps", "--format-version", "1",
        "--manifest-path", str(manifest),
    ]))
    for member in metadata["packages"]:
        for dep in member["dependencies"]:
            if dep["source"] is not None:
                name = dep["name"]
                package = locked[name]
                version = package["version"]
                require(dep["req"] in ("^" + version, "=" + version),
                        f"{member['name']} must declare {name} {version}")
                check_crate(name, version, package["checksum"])
    # --locked makes Cargo itself report pending changes without writing files.
    subprocess.run(update_command(manifest, packages), check=True)


def check_workflow(text, tag, sha):
    workflow = yaml.safe_load(text)
    count = 0
    for job in workflow["jobs"].values():
        require("uses" not in job, "unreviewed reusable workflow")
        for step in job["steps"]:
            if "uses" in step:
                require(step["uses"] == f"actions/checkout@{sha}",
                        f"unreviewed action or stale pin (expected actions/checkout {tag} {sha})")
                require(step.get("with", {}).get("persist-credentials") is False,
                        "checkout must disable persisted credentials")
                count += 1
    comments = re.findall(r"^\s*# actions/checkout (\S+)\s*$", text, re.MULTILINE)
    require(count and comments == [tag] * count, f"label every checkout with {tag}")


def check_actions():
    url = "https://api.github.com/repos/actions/checkout"
    tag = json.loads(fetch(f"{url}/releases/latest"))["tag_name"]
    require(re.fullmatch(r"v\d+\.\d+\.\d+", tag), "invalid latest checkout tag")
    ref = json.loads(fetch(f"{url}/git/ref/tags/{tag}"))["object"]
    if ref["type"] == "tag" and re.fullmatch("[0-9a-f]{40}", ref["sha"]):
        ref = json.loads(fetch(f"{url}/git/tags/{ref['sha']}"))["object"]
    require(ref["type"] == "commit" and re.fullmatch("[0-9a-f]{40}", ref["sha"]),
            "checkout tag must resolve to a commit")
    folder = Path(".github/workflows")
    require((folder / "ci.yml").is_file(), "missing ci.yml")
    for path in folder.iterdir():
        if path.suffix in (".yml", ".yaml"):
            check_workflow(path.read_text(), tag, ref["sha"])


if __name__ == "__main__":
    try:
        if sys.argv[1:] == ["--metadata"]:
            check_metadata()
            sys.exit(0)
        if sys.argv[1:] == ["--images"]:
            version = tomllib.loads(Path("rust-toolchain.toml").read_text())["toolchain"]["channel"]
            check_images(version, verify_registry=True)
            sys.exit(0)
        require(len(sys.argv) == 1, "unexpected arguments")
        check_rust()
        check_workspace(Path("Cargo.toml"))
        check_workspace(Path("fuzz/Cargo.toml"))
        check_tools()
        check_actions()
    except (OSError, ValueError, KeyError, IndexError, TypeError, subprocess.SubprocessError,
            yaml.YAMLError) as error:
        sys.exit(f"tooling freshness: {error}")
    print("tooling freshness: ok")
