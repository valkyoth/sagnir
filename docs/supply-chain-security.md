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
outputs against independently reproducible builds. The repository release gate
verifies crate archive checksums and locked versions; toolchain provenance is an
environment control.
