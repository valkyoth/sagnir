# Sagnir Toolchain Policy

Status: policy

Sagnir currently pins [Rust stable 1.101.0](https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/).
Release builds use Cargo's `trim-paths` setting to avoid embedding local
source paths in diagnostic strings and other compiler-generated output.

## Update Rule

The release gate runs `scripts/check_latest_crates.sh`. It checks the official
stable Rust manifest, both container pins for consistency, direct dependency
versions and checksums against crates.io, and compatible updates in both
lockfiles using Cargo's locked resolver. It checks installed and CI-pinned
security tools, checks `cargo fuzz` and `cargo sbom` when installed, and
verifies every checkout step against the latest release commit. Fetch or
parsing errors stop the gate. The release smoke also needs rootless Podman,
Skopeo and sha256sum to check both registry digests against the
[container image policy](container-image-policy.md) and test initialization.

Use Python 3.11+ with system or virtual-environment PyYAML, ripgrep, curl,
and the versions of `cargo deny` and `cargo audit` pinned by
`scripts/install_security_tools.sh`. The tooling uses isolated Python, not
packages from the user site. These are check-time dependencies only.
The [CI installer](supply-chain-security.md#ci-tool-builds) also uses
GNU patch, tar and sha256sum. Fuzz runs use nightly and `cargo fuzz`;
generating the workspace SPDX inventory requires `cargo sbom`. Neither is
necessary to build the core or the CLI.

With `rustix` 1.1.7 and `errno` 0.3.15, Cargo can select two Windows binding
versions for the Unix-only dependency graph. After a general update use
`cargo update -p windows-sys@0.101.0 --precise 0.61.2` if needed. The gate
checks the newest non-yanked 0.61 patch shared by both constraints, and
asks Cargo to update every other registry package under `--locked`. The
special case expires on either parent update. Duplicate versions stay denied.

Before changing the toolchain:

1. Check the official Rust release announcements.
2. Read the release notes for compatibility and security changes.
3. Run `scripts/checks.sh`.
4. Update this document and release notes.

## Crate Rule

Before adding a third-party crate:

1. Check crates.io for the latest stable version.
2. Review license compatibility with EUPL-1.2.
3. Review maintenance and advisory status.
4. Add tests that cover behavior introduced by the crate.
5. Run `cargo deny check` and `cargo audit`.

Current third-party dependencies are kept narrow. `getrandom` is admitted only
in the shared filesystem store to obtain cross-platform operating-system
entropy for realm IDs. `rustix` is admitted only on Unix targets so local-store
initialization can use safe handle-relative filesystem operations. `subtle`
provides timing-hardened equality and `sanitization` provides the project's
`no_std` secret-clearing policy.
