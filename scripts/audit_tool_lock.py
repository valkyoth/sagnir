"""Audit only the bootstrapped cargo-audit tool, never a Sagnir lockfile."""

import hashlib
import json
import subprocess
import sys
import tomllib
from pathlib import Path


# Bound to this specific upstream release plus our reviewed lock delta.
AUDIT_LOCK = "a42c47cfbf9459bbd8f7c47cff8cbe16221a32ea046b182a74c39712c99b8bc2"
HEAPLESS_IDS = {f"RUSTSEC-2026-{n:04}" for n in range(574, 583)}


def verify_report(report, lock_digest, features):
    vulnerabilities = report["vulnerabilities"]
    if vulnerabilities["found"] or vulnerabilities["count"] or vulnerabilities["list"]:
        raise ValueError("cargo-audit build contains a vulnerability")
    reviewed = []
    for kind, entries in report["warnings"].items():
        for entry in entries:
            package = entry["package"]
            advisory = entry["advisory"]["id"]
            if not (lock_digest == AUDIT_LOCK and kind == "unsound"
                    and (package["name"], package["version"]) == ("heapless", "0.8.0")
                    and advisory in HEAPLESS_IDS and features == "faster-hex v0.10.1 alloc,std"):
                raise ValueError(f"unreviewed cargo-audit warning: {kind} {advisory}")
            reviewed.append(advisory)
    return sorted(reviewed)


def main(audit, directory):
    lock = directory / "Cargo.lock"
    raw = lock.read_bytes()
    report = json.loads(subprocess.check_output(
        [audit, "audit", "--no-fetch", "--json", "--file", lock]
    ))
    features = ""
    if report["warnings"]:
        # For this lock, heapless is referenced only by faster-hex, whose
        # only import of it is under cfg(not(feature = "alloc")).
        parents = [p["name"] for p in tomllib.loads(raw.decode())["package"]
                   if "heapless" in p.get("dependencies", [])]
        if parents == ["faster-hex"]:
            features = subprocess.check_output([
                "cargo", "tree", "--color", "never", "--manifest-path", directory / "Cargo.toml",
                "--locked", "--offline", "--prefix", "none", "--depth", "0",
                "--format", "{p} {f}", "--edges", "normal,build", "-i", "faster-hex@0.10.1",
            ], text=True).strip()
    reviewed = verify_report(report, hashlib.sha256(raw).hexdigest(), features)
    if reviewed:
        print("cargo-audit only: unreachable heapless warnings:", ", ".join(reviewed))
    print("cargo-audit tool lock: checked")


if __name__ == "__main__":
    try:
        main(sys.argv[1], Path(sys.argv[2]))
    except (OSError, ValueError, KeyError, TypeError, subprocess.CalledProcessError) as error:
        sys.exit(f"cargo-audit tool lock: {error}")
