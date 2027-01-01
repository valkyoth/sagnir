"""Offline regression checks for the maintenance and release gates."""

import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import check_tooling as gate


SCRIPTS = Path(__file__).resolve().parent


class ToolingTests(unittest.TestCase):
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
