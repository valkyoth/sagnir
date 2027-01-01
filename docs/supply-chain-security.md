# Sagnir Supply-Chain Security

Status: policy

Sagnir treats dependency updates, build scripts, CI edits, release scripts,
procedural macros, and native build dependencies as executable supply-chain
changes.

Cryptographic provider changes are high-risk supply-chain changes. A provider
for password hashing, AEAD encryption, key wrapping, hardware keys, OS keychain
integration, or post-quantum algorithms must have explicit admission notes,
license review, maintenance review, tests, and release-note coverage.

Before any native public-key operation, enforce the
[post-quantum policy](signature-policy.md) across the provider's feature and
dependency graphs, including fallback backends. Check official revisions and
errata, platform support, secret handling, independent vectors and resource
limits. A dependency update is not suite admission. If no maintained provider
meets these requirements and the dependency policy below, leave the feature
disabled rather than adding a local primitive or weakening either policy.

Rules:

- use crates.io releases unless a documented exception is approved;
- deny unknown registries and unknown git sources;
- deny wildcard dependency requirements;
- keep license exceptions narrow;
- check latest stable crate versions before adding or updating dependencies;
- run `scripts/security_tool_gate.sh` before release;
- install CI security tools from checksum-verified crate archives;
- update release notes for dependency changes;
- add tests for behavior introduced by a dependency.

Sagnir admits `subtle` for constant-time byte comparison before live signature
verification, HMAC verification, AEAD tag checks, or secret-dependent proof
checks rely on those paths.

The security-policy validator requires `subtle` and `sanitization` in the
workspace and checks both lockfiles for prohibited dependencies. This keeps
constant-time comparison and explicit memory sanitization policy admission
ahead of live crypto implementation. `zeroize` is not admitted in Sagnir; use
`sanitization`, which is `no_std` by default and follows the project's security
review process.

The hardcoded credential scanner supports `scanner:allow` only in documentation,
release notes, or reviewed fixtures. It is rejected in trusted code, scripts,
CI configuration, root metadata, and root documentation. Use it only for
intentionally non-secret placeholder lines, and keep the surrounding value
obviously non-production.

Current admitted third-party Rust dependencies must remain narrowly scoped,
current, license-reviewed, and covered by release notes when they change.
`getrandom` is admitted as Sagnir's cross-platform operating-system entropy
boundary. Its current implemented use is new realm IDs; planned cryptographic
uses include key generation, independently wrapped DEKs, private-locator keys,
nonces, salts, randomized signatures, and randomized encryption inputs.

All entropy-dependent operations must fail closed when the operating-system
source is unavailable. Sagnir must never fall back to timestamps, process IDs,
counters, hardware clocks, ordinary pseudorandom generators, or deterministic
test RNGs. Fork/reseed, VM-clone, suspend/resume, early-boot, repeated-output,
and compromised-source behavior require explicit tests before cryptographic
use. Deterministic RNGs are test-only dependencies and must be absent from
production feature graphs. Health checks may use guarantees exposed by an
admitted operating-system or hardware interface, but Sagnir must not claim to
estimate source entropy from software output.

`rustix` is admitted only for Unix initialization in `sagnir-store-fs`. It provides
safe handle-relative filesystem wrappers without allowing unsafe code in
Sagnir or admitting a larger capability stack.

Highest-assurance deployments should build release tooling from a pinned,
attested Rust distribution or compare installed `cargo deny` and `cargo audit`
outputs against independently reproducible builds. The freshness gate checks
installed versions, not the build provenance of an existing local executable.

## CI Tool Builds

The GitHub installer verifies upstream archives and the **resulting** tool
lockfiles before invoking `cargo install --locked`. The two version-specific
deltas in `scripts/tool-locks/` change only registry versions and checksums.
They are not patches to Rust source or dependencies of Sagnir. The installer
audits both external tool lockfiles after bootstrap. The audit cannot protect
the initial build itself; review and hash the exact inputs before updating CI.

- Both published tool locks pinned yanked Serde packages and an affected
  [serde_json](https://rustsec.org/advisories/RUSTSEC-2026-0650) release. Use
  Serde 1.0.230 and serde_json 1.0.158 for these builds.
- For cargo-audit 0.23.0, the reviewed delta also updates pin-project-lite,
  rustix, libc, [url](https://rustsec.org/advisories/RUSTSEC-2026-0592),
  form_urlencoded, [quinn-proto](https://rustsec.org/advisories/RUSTSEC-2026-0523)
  and [quinn-udp](https://rustsec.org/advisories/RUSTSEC-2026-0538). A finding in
  a lockfile does not by itself establish reachability in the executable.
- Only for this exact cargo-audit lock, `scripts/audit_tool_lock.py` reports
  nine reviewed `heapless` 0.8.0 warnings (RUSTSEC-2026-0574 through
  RUSTSEC-2026-0582). The [fixed line](https://rustsec.org/advisories/RUSTSEC-2026-0574)
  is outside the 0.8 constraint. Only `faster-hex` 0.10.1 references that
  dependency and its only import is compiled out with `alloc`. Verify the
  actual normal/build features are exactly `alloc,std`. Any other warning,
  vulnerability, changed graph or feature mismatch blocks the review. Remove
  this exception when updating the tool or when the dependency is fixed or
  gone. No exceptions apply to the Sagnir or fuzz lockfile.

Regenerate a delta only from a freshly verified archive. Use targeted
`cargo update -p <package>` on a disposable copy, review the lock-only
diff, audit the result, and generate a unified diff with `diff -U0 -F '^name ='`
and both labels set to `Cargo.lock`. Pin its resulting lock checksum in the
installer. Test the installer with an empty `CARGO_INSTALL_ROOT` to avoid
replacing local tools. Never run an unlocked update in CI.
