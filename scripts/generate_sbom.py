"""Publish the workspace SPDX inventory only when it matches the locked build."""

import json
import subprocess
import sys
import tempfile
import tomllib
from collections import Counter
from pathlib import Path


def inventory(packages, version):
    return Counter((package["name"], package[version]) for package in packages)


def verify_inventory(document, lock):
    if document["spdxVersion"] != "SPDX-2.3" or document["SPDXID"] != "SPDXRef-DOCUMENT":
        raise ValueError("expected an SPDX 2.3 document")
    if not lock["package"] or inventory(document["packages"], "versionInfo") != inventory(
        lock["package"], "version"
    ):
        raise ValueError("SBOM package names or versions differ from Cargo.lock")


def generate():
    lock = Path("Cargo.lock")
    original = lock.read_bytes()
    subprocess.run(["cargo", "metadata", "--locked", "--format-version", "1"],
                   stdout=subprocess.DEVNULL, check=True)
    data = subprocess.check_output(["cargo", "sbom", "--output-format", "spdx_json_2_3"])
    verify_inventory(json.loads(data), tomllib.loads(original.decode()))
    if original != lock.read_bytes():
        raise ValueError("Cargo.lock changed during SBOM generation")

    directory = Path("sbom")
    if directory.is_symlink():
        raise ValueError("refusing a linked SBOM directory")
    directory.mkdir(mode=0o700, exist_ok=True)
    target = directory / "sagnir.spdx.json"
    with tempfile.NamedTemporaryFile(dir=directory, delete=False) as output:
        temporary = Path(output.name)
        try:
            output.write(data)
            output.close()
            temporary.replace(target)
        finally:
            temporary.unlink(missing_ok=True)
    print(f"verified workspace package inventory: {target}")


if __name__ == "__main__":
    try:
        generate()
    except (OSError, ValueError, KeyError, TypeError, subprocess.CalledProcessError) as error:
        sys.exit(f"SBOM not generated: {error}")
