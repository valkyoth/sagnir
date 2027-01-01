# Changelog

All notable Sagnir changes are recorded here.

## Unreleased

- Release the initialization lock explicitly, including on early errors.
  A concurrently spawned process retaining a duplicate descriptor could
  otherwise cause the next initialization to report a spurious busy lock.

- Breaking initialization change: refuse automatic identity creation when
  an existing layout has lost both realm and config. Require explicit
  [empty v0.9 adoption](docs/local-store.md#empty-v09-stores) for a complete,
  confirmed legacy layout. Request entropy before directory setup and
  check all seven cases of metadata loss across the library, CLI and daemon.

- Before retrying initialization, check every staging entry and retain
  handles through cleanup. Refuse unexpected links, special files, unsafe
  permissions, oversized files and detected substitutions.
- Disable terminal colors in parsed Cargo listings and dependency trees so
  CI cannot skip optional tool checks due to display formatting.

- Check both registry image digests during the rootless release smoke.
  Run the CLI without networking or extra capabilities, and verify a dry
  run followed by two real initializations on a disposable mounted project.

- Corrected yanked or RustSec-affected packages in the CI security tools'
  published lockfiles. Verify both resulting digests and audit the builds.
  See the [tool-only warning review](docs/supply-chain-security.md#ci-tool-builds).
  Check optional fuzz and SBOM tool versions when present. Require a matching
  workspace SPDX inventory instead of accepting a Cargo metadata fallback.

- Retain required Unix store directory handles through completion and
  recheck identity and permissions. Validate existing file types before
  opening and recheck the handle. Unsupported backends no longer resolve
  the supplied path.

- Added a [roadmap by user outcome](ROADMAP.md) and checks for milestone
  order, references and release stops. Clarified when governance can sign,
  when switching can write files and how scoped local drafts, previews,
  recovery and proof-based promotion differ.

- Added single-line UTF-8 `ChangeTitle` (up to 256 bytes) and
  `ChangeRef::with_title`, retaining the existing name-based constructor.
  Redacted titles, names and lexical paths in debug output.
- Breaking scaffold changes: `PolicyDecision::new` returns a `Result` and
  rejects outstanding obligations with `Allow`. Diagnostic proof reports
  cannot accept `Allow`. Removed `VerificationToken`, `ProofReport::verified`,
  `SymlinkBoundaryProof` and `VerifiedWorktreePath`. There was no live
  verifier or worktree resolver to produce these detached tokens.

- Breaking pre-1.0 crypto scaffold change: tags 1 (Ed25519), 2 (unspecified
  ML-DSA) and 3 (hybrid) now return `UnknownAlgorithm`. Removed the hybrid
  parser. Tags 4, 5 and 6 require exact ML-DSA-44, ML-DSA-65 and ML-DSA-87
  signature sizes. `OwnedSignature::algorithm()` now returns an `Option` and
  is `None` after clearing. No released store persists native signatures.
- Made post-quantum public-key operations mandatory in the roadmap, with
  pure ML-DSA-65 and ML-KEM-768 as first targets. This does not implement a
  provider or change the optional nature of encrypted storage.

- Bound live initialization to the working directory and visible lock. Refuse
  nested control roots, competing destinations, writable-by-others metadata,
  orphan files and new identities over populated stores. Check the metadata
  again after sync. See [recovery limits](docs/local-store.md#metadata-recovery)
  before retrying an interrupted setup. Dry runs now include the lock file.
- Fixed a panic on some four-byte UTF-8 path stems. Prevented partial writes
  on short codec, header and metadata buffers. Tightened numeric and whitespace
  validation in both metadata parsers and added round-trip fuzz checks.
- Redacted parsed body and trailing data from debug output. Structural path
  queries now reject incomplete and cyclic graphs, and resolve IDs to bounded
  indices before traversal. No stored bytes were migrated.
- Updated Rust to 1.101.0 with release path trimming, refreshed both container
  images and lockfiles, and updated `getrandom` to 0.4.4, `rustix` to 1.1.7,
  `sanitization` to 2.2.2 and `cargo-deny` to 0.22.3. Kept checkout v7.0.1
  and `cargo-audit` 0.23.0. Restricted the build context and checkout credentials.
- Added locked dependency checks for both workspaces, checksum and CI pin
  verification, bare-metal and macOS CI coverage, and regression tests for
  release checks. Fixed silent scanner and documentation failures.

## 0.10.1

- v0.10.1 moves stateful initialization into `sagnir-store-fs` and adds
  local `sagad init`. Unix initialization now syncs the retained store and
  parent directories before success, including on an idempotent retry.

- Updated Rust to 1.100.0, including both container builders. Refreshed both
  Cargo lockfiles and migrated signature clearing to the `sanitization` 2.2.0
  fixed-array wipe API. CI now pins checkout v7.0.1, cargo-deny 0.22.0, and
  cargo-audit 0.23.0.

- Updated `sanitization` to 1.2.5, root transitive `bitflags` to 2.13.1, and
  fuzz build dependency `cc` to 1.3.0. Rust, security-tool, and GitHub Actions
  pins were already current at the maintenance check. The freshness gate now
  accepts compact GitHub API JSON while retaining exact tag and SHA checks.
- Updated the workspace and current documentation to Rust stable 1.97.1.
- Made terminal-fence activation explicitly dormant until causal stability,
  authenticated map proofs output-sensitive with subtree summaries, separated
  transparency map/log roots, and added a production secret-input milestone.
- Split authenticated-map algorithm admission from page implementation, changed
  terminal compaction to exact covered fences around permanent exceptions, and
  documented passphrase bootstrap's unavoidable offline-guessing boundary.
- Added bounded persistent authenticated-map pages, exact authority terminal
  fences and epoch archives, and explicit encrypted-genesis bootstrap profiles
  that resolve first-log key provisioning without silent plaintext fallback.
- Anchored logical authority state and physical log checkpoints in genesis and
  signed realm checkpoints, froze the base SHA3-256 commitment transcripts, and
  added a dedicated forward-only authority-log encryption cutover milestone.
- Moved capability reservations onto a formally modeled minimal authority
  transaction substrate, added a cross-domain bootstrap/genesis ceremony and a
  bounded unlock anti-oracle milestone, and made later WAL releases extend the
  same log without a legacy migration or dual authority source.
- Separated bootstrap, unlock, authoritative, and recovery crypto capabilities;
  added preallocated operation identities, canonical versus local work-cost
  layers, exact chunked-AEAD nonce/retry admission, and quarantine trusted-read
  boundaries. Removed transition-hash and portable-file-immutability assumptions.
- Added roadmap contracts for governed work-cost table selection, non-circular
  obligation template/instance IDs, authenticate-before-plaintext-release
  records, crash-idempotent operation capabilities, and integrity-bound
  quarantine capture. Clarified outer integrity versus sender authenticity and
  the detectable-on-reconciliation limit for disconnected clone forks.
- Added roadmap releases for schedule-independent authoritative work budgets,
  provider-assurance evidence trust, provider-only secret operations and honest
  plaintext declassification, exact CRC-32C and clone-safe encrypted WAL
  activation, obligation identity/evidence consumption, and privacy-preserving
  retained-handle bundle handoff with durable resume authority. Reserved
  canonical `Fact` naming until the fact compiler exists.
- Expanded the roadmap for confidential semantic commitments, redaction-safe
  sync and repair, invitation and recovery ceremonies, key transparency,
  encryption performance budgets, signed release provenance, and inherited
  threat-model/control-map updates.
- Clarified offline duplicate private identities, multi-value locator indexes,
  blind-storage deletion projections, redaction-safe backup restoration,
  pre-erasure verification evidence, private transparency monitoring, and
  signed OCI release manifests.
- Added the irreversible erasure state machine, mixed-content pack replacement
  protocol, separate erasure result properties, and corrected milestone
  ownership for receipts, availability repair, and archival integration.
- Added uncertain external key-destruction recovery, authenticated private
  locator indexes with replica quotas, conflict-safe duplicate representatives,
  redaction concurrency semantics, and signed cross-compartment movement to the
  roadmap.
- Added local wrapper-remnant protections, canonical destruction-evidence
  envelopes, terminal residual uncertainty, logarithmic authenticated locator
  indexes, quota continuity, and recursive CAS-bound compartment translation.
- Added escrowed offline quota rights, canonical composite-key B+ tree identity
  layers, typed and chunked compartment-translation proofs, sparse/redacted
  translation refusal, and private destruction-evidence visibility rules.
- Hardened the roadmap with stable logical-index leaves, history-independent
  authenticated-index normalization, governed index-commitment keys, safe
  offline-right retirement and non-retroactive quota ratification,
  least-privilege translation disclosure, and typed compartment-neutral
  commitments.
- Added pre-implementation admission stops for private indexing, compartment
  translation, and erasure evidence; completed multi-instance lookup,
  endpoint-local placement, partial-access root composition, authoritative
  quota expiry, honest target attestations, neutral-object lifecycle, and
  canonical redacted-placeholder requirements.
- Expanded the roadmap with a pre-sync sealed-private invariant closure gate,
  exact encryption-instance and opaque compartment-handle lifecycles,
  semantic-ledger/index completeness proofs, a full authoritative
  time/revocation substrate, and format-local fuzzing and performance rejection.
- Defined bounded projection replay certificates, independent witness
  governance, non-reusable creation-operation reservations, reproducible model
  coverage, isolated admission prototypes, and measurable privacy profiles.
- Added independent projection implementation diversity, evidence-preserving
  evaluator remediation, production-provider side-channel assurance, runtime
  privacy-profile health, and detailed cryptographic pentest coverage.
- Restored the simple solo-maintainer release loop: Codex implements and fixes,
  the maintainer pentests and reports CI status, and tagging waits for both to
  be green plus explicit instruction.
- Expanded the roadmap with shared audited store backends, cumulative decode
  budgets and atomic encoding, continuous first-admission fuzzing, body-derived
  typed graph admission, explicit filesystem durability profiles, opaque secret
  handles, deterministic fact/query semantics, exact cryptographic suite IDs,
  and honest blind-remote bundle claims.
- Corrected roadmap prerequisite ordering for shared store backends, durable
  parent publication, opaque signing handles, exact suite identity, diagnostic
  causal queries, and quarantined bundle admission. Added non-cloneable parallel
  budget leases, streaming encoder atomicity, WAL incarnation/nonce/locked-
  recovery rules, typed parameterized obligations, incomplete-query semantics,
  provider-independent suite identity, typed ingest capabilities, and fully
  bound resumable bundle checkpoints.

## 0.10.0

Status: implementation stop.

- Added canonical `.saga/realm.toml` and `.saga/config.toml` metadata.
- Added cryptographically random, nonzero, 256-bit realm identity creation
  through the operating-system random source.
- Added bounded allocation-free profile, verification mode, memory budget,
  parallelism, graph-entry, and graph-reference parsing in `sagnir-store`.
- Added the strict `standard` default profile with `lazy-cone` metadata and a
  `512MiB` memory budget.
- Added atomic owner-only metadata writes, bounded reads, Unix directory sync,
  symlink refusal, malformed metadata rejection, and interrupted temp cleanup.
- Closed the first v0.10.0 pentest finding by rejecting symlinked store
  directories before writes and covering both root and nested redirection.
- Replaced PID-liveness lock recovery with cross-platform operating-system file
  locks that release automatically when a process exits or crashes.
- Closed the second v0.10.0 pentest pass by anchoring Unix initialization to
  retained directory handles, rejecting normalized aliases of restricted
  roots, completing bounded reads across short-read filesystems, and rejecting
  non-Unicode CLI arguments without panicking.
- Admitted `rustix` 1.1.4 only for safe handle-relative Unix initialization;
  its dependency graph passes the no-duplicate crate policy.
- Closed the third v0.10.0 pentest pass by rejecting foreign-owned Unix stores,
  retaining and rechecking root/store identities, verifying temporary-file
  identity through commit, and refusing detached initialization success.
- Disabled stateful non-Unix initialization until the native Windows
  handle-relative backend and hosted race tests are complete; portable dry-run
  behavior remains available and Windows CI verifies the fail-closed boundary.
- Documented backup-first metadata recovery and planned non-mutating fsck repair
  output without allowing silent realm-ID or profile replacement.
- Added idempotent metadata preservation and upgrades for valid v0.9.0
  format-only stores.
- Updated the workspace to Rust 1.97.0 and `sanitization` 1.2.4.
- Updated the checksum-pinned CI security tooling to `cargo-deny` 0.20.2.
- Updated standalone fuzz dependency checks for the `cargo-deny` 0.20 CLI.
- Admitted `getrandom` 0.4.3 only at the CLI entropy boundary.
- Extended workspace-version drift checks to the standalone fuzz manifest.
- Added v0.10.0 release notes, pentest placeholder, and release gate.

## 0.9.0

Status: implementation stop.

- Added `saga init` as the first stateful local command.
- Added `saga init --dry-run` to show the planned `.saga/` layout without
  writing files.
- Added stable `.saga/FORMAT` content and initialization layout constants in
  `sagnir-store`.
- Added idempotent init behavior for existing valid stores.
- Added cleanup for stale `.saga/FORMAT.tmp` files left by interrupted init.
- Hardened first filesystem I/O after pentest review with owner-only Unix
  permissions, bounded format reads, sanitized path output, init locking,
  system-directory refusal, and secure release-gate temporary files.
- Recovered malformed or dead Linux init locks without weakening active
  concurrent init protection, tightened exact `.saga/FORMAT` reads, and
  expanded system-directory refusal for common macOS roots.
- Aligned workspace crate versions with the `v0.9.0` release line.
- Tightened object graph stack-budget enforcement and cycle diagnostics.
- Documented that proof verification and WAL authentication remain scaffolded
  and must not be treated as live security gates yet.
- Added v0.9.0 release notes, pentest placeholder, and release gate.

## 0.8.0

Status: tagged in-memory object graph release.

- Added a fixed-capacity, `no_std` in-memory object graph table.
- Added typed object references that bind the expected target object kind.
- Added missing-reference detection with the exact unresolved reference in the
  verification report.
- Added an acyclic graph policy for pre-persistence object relationships.
- Added graph traversal tests proving reachable and unreachable object paths.
- Hardened graph traversal and verification to use bounded iterative worklists
  instead of recursion.
- Added public object graph capacity constants for the admitted v0.8.0 budget.
- Added object graph fuzz targets for verification and path traversal.
- Bound WAL CRC-32C metadata to frame kind and transaction ID in addition to
  payload bytes while documenting that CRC is not adversarial authentication.
- Documented that hybrid signature parsing is length admission only and added a
  compile-time stack-budget guard for owned signatures.
- Added ObjectId keyed-hasher policy guidance for attacker-influenced maps.
- Addressed the second v0.8.0 pentest findings by reporting defensive graph
  invariant failures as invalid entries instead of false cycles.
- Split graph tests from production code to preserve the 500-line modularity
  policy.
- Added v0.8.0 release notes, pentest placeholder, and release gate.

## 0.7.0

Status: tagged domain-separated object identity release.

- Added canonical object ID display and parse support with the
  `sagnir-object-v1:<type>:<algorithm>:<digest>` format.
- Added fail-closed object type and hash algorithm name parsing.
- Added digest slice admission checks for algorithm-specific digest lengths.
- Added object identity collision-domain tests across all admitted object
  kinds.
- Kept object ID equality on the admitted `subtle`-backed timing-safe byte
  comparison path.
- Added the hash migration plan for future algorithm admission.
- Added SHA3-256 hash algorithm admission metadata for sensitive deployment
  profiles.
- Hardened proof report construction so `Verified` requires an opaque
  verification token.
- Tightened world, change, and state-root references to use typed ID wrappers.
- Split parsed object headers into named `header`, `body`, and `rest` fields.
- Preserved `subtle::Choice` through composed timing-sensitive comparisons.
- Added redacted object ID display for sealed private contexts.
- Added hybrid signature component parsing and sanitized signature envelope
  rejection.
- Added redacted hybrid signature debug output and removed implicit `Copy` from
  hybrid signature envelopes.
- Added worktree path proof types for future symlink-resolved filesystem I/O.
- Added WAL frame CRC-32c integrity metadata.
- Allowed empty-payload WAL structural frames while still verifying their
  CRC-32c checksum.
- Added parser fuzz targets for object IDs, bounded names, worktree paths, and
  codec byte strings.
- Added forward-compatible protocol enum annotations and security tooling
  extraction hardening.
- Made security tool archive extraction portable by validating archive paths
  before extraction instead of relying on GNU-specific tar flags.
- Split object identity tests into a focused test module to preserve the
  500-line implementation file policy.
- Added v0.7.0 release notes, pentest placeholder, and release gate.

## 0.6.0

Status: tagged object header format release.

- Split `sagnir-object` into focused identity and header modules.
- Added fixed-width object header parsing and writing with magic, object type,
  format version, body length, and flags fields.
- Added fail-closed object type, format version, body length, and flags
  admission for object headers.
- Tightened object-header parsing so declared body bytes must be available at
  the parser boundary.
- Added a duplicate-field tracker for future variable header parsing.
- Admitted `subtle` for constant-time byte comparison and `sanitization` for
  owned signature-byte clearing without admitting `zeroize`.
- Tightened ML-DSA and hybrid signature-envelope admission to concrete
  algorithm sizes.
- Added an active object-header fuzz target package.
- Addressed the first v0.6.0 pentest findings across constant-time equality,
  signature bounds, parser body availability, sanitization policy, fuzz target
  activation, and header-length maintenance.
- Addressed the second v0.6.0 pentest findings across parser length comparison,
  fuzz workspace review documentation, NCSA license admission notes, and
  owned-signature stack-cost documentation.
- Addressed the third v0.6.0 pentest findings across explicit fuzz dependency
  policy, root license-policy scope, object-header flag naming, and
  zero-length structured body rejection.
- Added v0.6.0 release notes, pentest placeholder, and release gate.

## 0.5.0

Status: release-ready canonical scalar encoding release.

- Split `sagnir-codec` into module wiring and canonical scalar encoding.
- Added fixed-width little-endian `u16`, `u32`, and `u64` readers and writers.
- Added canonical byte-string and bounded list-length helpers.
- Preserved the existing length-prefixed byte API as byte-string aliases.
- Expanded malformed scalar tests for short buffers, truncated payloads, and
  caller-bound violations.
- Addressed the first v0.5.0 pentest findings across dotfile path rejection,
  signature bounds, credential scanning, scanner bypass policy, bundle count
  arithmetic, controlled error display, and hybrid signature composition policy.
- Addressed the second v0.5.0 pentest finding by enforcing exact 64-byte
  Ed25519 signature envelope admission.
- Added v0.5.0 release notes, pentest placeholder, and release gate.

## 0.4.0

Status: tagged core IDs and bounds release.

- Split `sagnir-core` into focused error, ID, and name modules.
- Added concrete typed ID wrappers for realm, world, change, revision, state,
  fact, object, operation, and bundle IDs.
- Added explicit current-format admission through `FormatVersion::try_new`.
- Expanded allocation-free bounded-name tests for oversize names, invalid
  bytes, slash handling, and control-path aliases.
- Addressed the first v0.4.0 pentest findings across timing-hardened equality,
  bounded length-prefix decoding, Windows path aliases, obligation emptiness,
  crypto dependency admission gates, multiple-version dependency bans, and
  cryptographic envelope copying.
- Addressed the second v0.4.0 pentest findings across diff-forcing comparison,
  secret/key-material `Copy` guard coverage, and codec control-flow clarity.
- Added v0.4.0 release notes, pentest placeholder, and release gate.

## 0.3.0

Status: tagged CLI router release.

- Added a testable `saga` CLI router.
- Added golden-output tests for help, version, unknown-command, and
  extra-argument behavior.
- Added stable command-line usage errors with exit code `2`.
- Tightened the modularity gate so non-generated Rust files over 500 lines fail
  without exception.
- Added release-gate freshness checks for Rust, compatible Cargo updates, CI
  cargo tools, and the pinned GitHub checkout action.
- Addressed the first v0.3.0 pentest findings across timing-hardened equality,
  path byte validation, typed format versions, redacted debug output,
  dependency policy, terminal-safe CLI errors, checked bundle totals, and
  checksum-verified CI security tool installation.
- Recorded the second v0.3.0 pentest review with no new introduced issues.
- Fixed CI freshness validation to read crates.io metadata directly instead of
  parsing `cargo info` output.
- Added v0.3.0 release notes, pentest placeholder, and release gate.

## 0.2.0

Status: tagged release-gate baseline.

- Added the v0.2.0 release gate baseline.
- Added reusable release-note and pentest-report validators.
- Added v0.2.0 release notes and pentest placeholder.
- Addressed the first v0.2.0 pentest findings.

## 0.1.0

Status: tagged foundation release.

- Initialized the Sagnir Rust workspace.
- Added the `saga` CLI scaffold.
- Added security, modularity, toolchain, implementation, and version planning
  documents.
