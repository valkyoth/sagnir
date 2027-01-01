#!/usr/bin/env sh
set -eu

cargo fmt --all --check
cargo fmt --manifest-path fuzz/Cargo.toml --all --check
scripts/check_shell_syntax.sh
python3 -I -m unittest discover -s scripts -p 'test_*.py'
scripts/check_doc_links.sh
scripts/validate-release-metadata.sh
scripts/validate-modularity-policy.sh check
scripts/validate-security-policy.sh check
scripts/check_latest_crates.sh
scripts/security_tool_gate.sh
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo check --locked --manifest-path fuzz/Cargo.toml --bins
