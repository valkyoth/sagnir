# Sagnir Fuzz Targets

Status: active targets

This directory contains Sagnir parser fuzz targets.

Use `cargo +nightly fuzz list` for the current targets. For example, run
bounded campaigns for object framing, paths and local metadata with:

```sh
cargo +nightly fuzz run object_header_parse -- -runs=10000
cargo +nightly fuzz run worktree_path_classify -- -runs=10000
cargo +nightly fuzz run store_metadata -- -runs=10000 -max_len=2049
```

The fuzz package is intentionally separate from the stable Rust workspace so
normal release gates do not require nightly tooling. The local and CI checks
compile every target and audit both lockfiles. Fuzz campaigns are pentest and
hardening evidence until a dedicated fuzz CI budget is admitted.

Check the standalone dependency graph with:

```sh
cargo deny --manifest-path fuzz/Cargo.toml --config fuzz/deny.toml check
```
