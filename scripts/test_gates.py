"""Offline regression checks for the maintenance and release gates."""

import json
import os
import subprocess
import tempfile
import unittest
from contextlib import chdir
from pathlib import Path
from unittest.mock import patch

import audit_tool_lock
import check_tooling as gate
import generate_sbom


SCRIPTS = Path(__file__).resolve().parent


class ToolingTests(unittest.TestCase):
    @patch.dict(os.environ, {"CARGO_TERM_COLOR": "always"})
    @patch.object(gate, "check_optional_tool")
    @patch.object(gate, "check_crate")
    @patch.object(subprocess, "check_output")
    def test_colored_ci_cannot_hide_optional_tools(self, output, _registry, check):
        def cargo(args, *, text):
            if "--list" in args:
                plain = args[-2:] == ["--color", "never"]
                return "    fuzz\n    sbom\n" if plain else "    \x1b[96mfuzz\x1b[0m\n"
            return f"cargo-{args[1]} 1.2.3\n"

        pins = "".join(f"CARGO_{tool}_VERSION=1.2.3\nCARGO_{tool}_SHA256=digest\n"
                       for tool in ("DENY", "AUDIT"))
        output.side_effect = cargo
        with patch.object(Path, "read_text", return_value=pins):
            gate.check_tools()
        self.assertEqual([call.args for call in check.call_args_list],
                         [("cargo-fuzz",), ("cargo-sbom",)])

    @patch.object(subprocess, "check_output")
    def test_image_selection_and_registry_digest(self, inspect):
        digest = "sha256:" + "a" * 64
        image = f"""ARG RUST_VERSION=1.2.3
ARG SAGNIR_RUST_VERSION=1.2.3
FROM docker.io/library/rust:1.2.3-bookworm@{digest} AS build
FROM docker.io/library/debian:stable-slim@{digest}
"""
        inspect.return_value = digest + "\n"
        with patch.object(Path, "read_text", return_value=image):
            gate.check_images("1.2.3", verify_registry=True)
            self.assertEqual(inspect.call_count, 2)
            inspect.return_value = "sha256:" + "b" * 64
            with self.assertRaisesRegex(ValueError, "review updated digest"):
                gate.check_images("1.2.3", verify_registry=True)
        for wrong in [image.replace("rust:1.2.3", "rust:1.2.2"),
                      image.replace("@" + digest, ""), image + "from unpinned\n",
                      image.replace(digest, "sha256:" + "b" * 64)]:
            with patch.object(Path, "read_text", side_effect=[image, wrong]), \
                    self.assertRaises(ValueError):
                gate.check_images("1.2.3")

    @patch.object(gate, "crate")
    @patch.object(subprocess, "check_output")
    def test_optional_tools_must_be_current_when_installed(self, output, crate):
        crate.return_value = {"crate": {"max_stable_version": "1.2.3"}}
        output.return_value = "cargo-fuzz 1.2.3\n"
        gate.check_optional_tool("cargo-fuzz")
        for value in ("cargo-fuzz 1.2.2", "unknown 1.2.3", ""):
            output.return_value = value
            with self.assertRaises(ValueError):
                gate.check_optional_tool("cargo-fuzz")

    def test_external_tool_review_never_applies_to_a_different_build(self):
        entry = {"package": {"name": "heapless", "version": "0.8.0"},
                 "advisory": {"id": "RUSTSEC-2026-0574"}}
        report = {"vulnerabilities": {"found": False, "count": 0, "list": []},
                  "warnings": {"unsound": [entry]}}
        digest = audit_tool_lock.AUDIT_LOCK
        features = "faster-hex v0.10.1 alloc,std"
        verify = audit_tool_lock.verify_report
        self.assertEqual(verify(report, digest, features), ["RUSTSEC-2026-0574"])
        for changed in [("0" * 64, features), (digest, ""), (digest, "faster-hex v0.10.1")]:
            with self.assertRaises(ValueError):
                verify(report, *changed)
        for item, replacement in [
            (entry["package"], {"name": "other"}),
            (entry["package"], {"version": "0.9.4"}),
            (entry["advisory"], {"id": "RUSTSEC-2026-0999"}),
            (report["warnings"], {"yanked": [entry]}),
            (report["vulnerabilities"], {"found": True}),
        ]:
            with patch.dict(item, replacement), self.assertRaises(ValueError):
                verify(report, digest, features)

    def test_all_checkout_steps_are_checked(self):
        sha = "1" * 40
        step = f"""      - name: Checkout
        # actions/checkout v1.2.3
        uses: actions/checkout@{sha}
        with:
          persist-credentials: false
"""
        first = "jobs:\n  a:\n    steps:\n" + step + "  b:\n    steps:\n"
        gate.check_workflow(first + step, "v1.2.3", sha)
        for change in (step.replace(sha, "2" * 40), step.replace("false", "true"),
                       step.replace("v1.2.3", "v1.0.0"), step.replace(sha, "main")):
            with self.assertRaises(ValueError):
                gate.check_workflow(first + change, "v1.2.3", sha)

    @patch.object(gate, "crate")
    def test_registry_version_digest_and_yank(self, crate):
        entry = {"num": "2.0.0", "checksum": "a" * 64, "yanked": False}
        crate.return_value = {"crate": {"max_stable_version": "2.0.0"}, "versions": [entry]}
        gate.check_crate("example", "2.0.0", "a" * 64)
        with self.assertRaises(ValueError):
            gate.check_crate("example", "1.0.0", "a" * 64)
        with self.assertRaises(ValueError):
            gate.check_crate("example", "2.0.0", "b" * 64)
        entry["yanked"] = True
        with self.assertRaises(ValueError):
            gate.check_crate("example", "2.0.0", "a" * 64)

    @patch.object(gate, "crate")
    def test_update_checks_transitives_and_unified_target_bindings(self, crate):
        packages = [{"name": n, "version": v, "source": "registry"} for n, v in [
            ("rustix", "1.1.7"), ("errno", "0.3.15"), ("windows-sys", "0.61.2"),
            ("libc", "0.2.192"),
        ]]
        crate.return_value = {"versions": [
            {"num": "0.61.2", "yanked": False}, {"num": "0.61.3", "yanked": True},
            {"num": "0.101.0", "yanked": False},
        ]}
        command = gate.update_command("Cargo.toml", packages)
        self.assertIn("libc", command)
        self.assertNotIn("windows-sys", command)
        crate.return_value["versions"][1]["yanked"] = False
        with self.assertRaises(ValueError):
            gate.update_command("Cargo.toml", packages)
        self.assertEqual(gate.update_command("fuzz/Cargo.toml", []),
                         ["cargo", "update", "--locked", "--manifest-path", "fuzz/Cargo.toml"])

    def test_metadata_checks_target_dependencies(self):
        tables = [
            {"workspace": {"members": [], "package": {
                "license": "EUPL-1.2", "version": "0.1.0", "rust-version": "1.0.0"}}},
            {"toolchain": {"channel": "1.0.0"}},
            {"target": {"cfg(unix)": {"dependencies": {
                "example": {"path": "../example", "version": "0.0.1"}}}}},
        ]
        with patch.object(Path, "read_text", return_value=""), \
                patch.object(gate.tomllib, "loads", side_effect=tables), \
                self.assertRaisesRegex(ValueError, "must pin example"):
            gate.check_metadata()


class InventoryTests(unittest.TestCase):
    def test_metadata_and_incomplete_inventories_are_not_sboms(self):
        lock = {"package": [{"name": "test", "version": "1.0.0"}]}
        package = {"name": "test", "versionInfo": "1.0.0"}
        valid = {"spdxVersion": "SPDX-2.3", "SPDXID": "SPDXRef-DOCUMENT",
                 "packages": [package]}
        generate_sbom.verify_inventory(valid, lock)
        for wrong in ([], [package, package], [dict(package, versionInfo="1.0.1")]):
            with self.assertRaises(ValueError):
                generate_sbom.verify_inventory(dict(valid, packages=wrong), lock)
        with self.assertRaises(KeyError):
            generate_sbom.verify_inventory({"packages": lock["package"]}, lock)

    @patch.object(subprocess, "run")
    @patch.object(subprocess, "check_output")
    def test_failed_inventory_generation_preserves_previous_output(self, output, _run):
        with tempfile.TemporaryDirectory() as root, chdir(root):
            Path("Cargo.lock").write_text('[[package]]\nname="test"\nversion="1"\n')
            Path("sbom").mkdir()
            target = Path("sbom/sagnir.spdx.json")
            target.write_bytes(b"previous")
            output.side_effect = subprocess.CalledProcessError(101, "cargo sbom")
            with self.assertRaises(subprocess.CalledProcessError):
                generate_sbom.generate()
            self.assertEqual(target.read_bytes(), b"previous")
            output.side_effect = None
            output.return_value = json.dumps({"packages": []})
            with self.assertRaises(KeyError):
                generate_sbom.generate()
            self.assertEqual(target.read_bytes(), b"previous")


class ScriptTests(unittest.TestCase):
    def test_link_check_does_not_lose_errors_in_a_subshell(self):
        with tempfile.TemporaryDirectory() as root:
            readme = Path(root) / "README.md"
            readme.write_text("[missing](missing.md#example) [ok](README.md)\n")
            result = subprocess.run([SCRIPTS / "check_doc_links.sh"], cwd=root,
                                    text=True, capture_output=True)
            self.assertEqual(result.returncode, 1)
            self.assertIn("missing.md", result.stderr)

    def test_scan_io_error_fails_closed(self):
        with tempfile.TemporaryDirectory() as root:
            result = subprocess.run([SCRIPTS / "validate-security-policy.sh"], cwd=root,
                                    text=True, capture_output=True)
            self.assertEqual(result.returncode, 2)
            self.assertIn("scan failed", result.stderr)

    def test_copy_check_includes_visibility_and_attributes(self):
        with tempfile.TemporaryDirectory() as root:
            for path in ("crates", "tools", "tests", "fuzz/fuzz_targets"):
                (Path(root) / path).mkdir(parents=True)
            (Path(root) / "crates/example.rs").write_text(
                "#[derive(Debug, Copy)]\n#[repr(C)]\npub(crate) struct SigningKey;\n")
            result = subprocess.run([SCRIPTS / "validate-security-policy.sh"], cwd=root,
                                    text=True, capture_output=True)
            self.assertEqual(result.returncode, 1)
            self.assertIn("must not derive Copy", result.stderr)
