# Sagnir Security Controls

Status: baseline control map

| Area | Control | Current Status | Evidence |
| --- | --- | --- | --- |
| Toolchain | Rust stable `1.101.0` pinned | Active | `rust-toolchain.toml` |
| Release arithmetic | Release profile keeps overflow checks enabled | Active | `Cargo.toml` |
| Core runtime | Trusted library crates are `no_std` where practical | Active | crate roots |
| Dependency policy | License, source, wildcard, and advisory checks | Configured | `deny.toml` |
| Security reporting | Private-first vulnerability handling | Configured | `SECURITY.md` |
| Unsafe code | Forbidden in trusted scaffold | Active | crate roots and `scripts/validate-security-policy.sh` |
| Hardcoded credentials | Targeted scan rejects common credential, token, key, PEM private key, and JWT literal patterns | Active | `scripts/validate-security-policy.sh` |
| Modularity | Focused crates and file-size gate | Active | `docs/modularity-policy.md` |
| Canonical identity | Object type is part of identity metadata and object graph references are checked before persistence with bounded iterative traversal | Scaffolded | `sagnir-object` |
| Verification scale | Large-world verification uses bounded chunks, changed-cone traversal, cached proofs, and explicit resource budgets for full-world mode | Planned | `docs/IMPLEMENTATION_PLAN.md`, `docs/VERSION_PLAN.md` |
| Remote trust preflight | Clone, bundle import, and sync compare remote verification requirements with local budgets before trust or materialization | Planned | `docs/IMPLEMENTATION_PLAN.md`, `docs/VERSION_PLAN.md` |
| Verifiable archival | Future compressed archive packs retain immutable receipts and root commitments before any cold-history pruning | Planned | `docs/IMPLEMENTATION_PLAN.md`, `docs/VERSION_PLAN.md` |
| Object ID hashing | `TypedId` and `ObjectId` map users must keep Rust's randomized default hasher or an audited keyed hasher for attacker-influenced sets | Policy | `sagnir-core`, `sagnir-object` |
| Local store init | Shared Unix initialization, portable dry-run planning, fail-closed unsupported backends, retained root/store and required child handles, owner and attachment checks, no-follow entry checks before and after open, bounded reads, OS locking and bounded staging-file cleanup with identity rechecks | Active | `sagnir-store-fs`, `sagnir-cli`, `sagad` |
| Realm identity | Nonzero 256-bit realm IDs come from the operating-system random source and use strict lowercase canonical encoding | Active | `sagnir-store`, `sagnir-store-fs` |
| Local configuration | Allocation-free bounded parsing rejects unknown, duplicate, malformed, oversized, and out-of-range realm/config metadata | Active | `sagnir-store` |
| Metadata persistence | Handle-relative, no-replace publication checks file identities. Initialization binds the visible lock, syncs the store then its parent, and checks the metadata pair again. Partial metadata and group/other-writable files are refused. | Active on Unix | `sagnir-store-fs`, `docs/local-store.md` |
| Local store | WAL frame kinds and WAL CRC-32C metadata bound to frame kind, transaction ID, and payload for crash-corruption detection | Scaffolded | `sagnir-store` |
| WAL authentication | WAL data must not gate security decisions, network sync, or trusted replay until keyed frame authentication or encrypted frame authentication is implemented | Planned | `sagnir-store`, `docs/local-store.md` |
| Worktree safety | Lexical validation only. No path or detached proof grants I/O; future access requires root-bound handles | Scaffolded | `sagnir-worktree` |
| Intent text | Single-line UTF-8 titles bounded separately from names and paths, with control and bidi formatting rejection | Scaffolded | `sagnir-change`, `bounded_name_parse` |
| Policy | Diagnostic decisions cannot allow outstanding obligations; exhaustive 16-bit rejection tests | Scaffolded | `sagnir-policy` |
| Proof | Diagnostic reports cannot claim verification or policy allowance | Scaffolded | `sagnir-proof` |
| Crypto agility | Signature algorithm and envelope metadata | Scaffolded | `sagnir-crypto` |
| Algorithm admission | Unknown hash and signature algorithms fail closed at parse boundaries | Scaffolded | `sagnir-object`, `sagnir-crypto` |
| Signature bounds | ML-DSA-44, ML-DSA-65 and ML-DSA-87 tags require exact lengths. Retired tags 1 through 3 fail closed | Scaffolded | `sagnir-crypto` |
| Signature storage | `OwnedSignature` inline stack budget is documented and compile-time guarded | Scaffolded | `sagnir-crypto` |
| Post-quantum authority | ML-DSA-65 and ML-KEM-768 first targets. No live verifier, key exchange, classical or hybrid fallback. Require separate suite, provider and realm admission | Planned | `docs/signature-policy.md`, `docs/VERSION_PLAN.md` |
| Cryptographic side channels | Every production provider/backend declares bounded constant-time guarantees, platform and fallback scope, invalid-input response behavior, secret-copy/zeroization limits, timing-regression evidence, and excluded local or microarchitectural adversaries | Planned | `sagnir-crypto`, `docs/vault-encryption.md`, `docs/VERSION_PLAN.md` |
| Redacted debug output | Signature envelopes, typed IDs, object IDs, names, titles and worktree paths redact sensitive bytes in `Debug` output | Scaffolded | `sagnir-core`, `sagnir-object`, `sagnir-crypto`, `sagnir-change`, `sagnir-worktree` |
| Native encrypted realms | Encrypted `.saga/` storage, lock/unlock, recipient wrapping, crypto epochs, and leak scanning | Planned | `docs/vault-encryption.md` |
| Sealed-private identity | Immutable confidential semantic commitments are separated from rotatable private locators and ciphertext storage IDs; blind-store metadata must expose none of the semantic commitment or translation mapping | Planned | `sagnir-object`, `docs/vault-encryption.md`, `docs/VERSION_PLAN.md` |
| Private duplicate identity | A uniquely represented composite-key authenticated index keys every semantic commitment and context-bound random-nonce encryption instance separately; duplicate-identity and instance-fanout rights are distinct, stable logical leaves exclude mutable placement, and roots are separately keyed and signed/checkpointed | Planned | `docs/vault-encryption.md`, `docs/VERSION_PLAN.md` |
| Index completeness | Deterministic semantic-ledger projection uses authenticated replay certificates, bounded delta chains, mandatory rebuild cadence, full-view execution, independently developed evaluator diversity, disagreement quarantine, evidence-preserving migration, and governed witnesses to prevent omission/invention and verification amplification; partial-access trust is explicit | Planned | `docs/protocol.md`, `docs/VERSION_PLAN.md` |
| Creation reservations | Replica-incarnation-bound random operation reservations are durable before use, consumed idempotently once or authenticated-cancelled, and never reused after crash, abandonment, expiry, cancellation, or uncertainty | Planned | `docs/protocol.md`, `docs/VERSION_PLAN.md` |
| Projection witnesses | Canonical statements distinguish full replay from supplied-evidence validation; threshold policy enforces principal/domain independence, Sybil resistance, key lifecycle, equivocation evidence, and fail-closed unavailability | Planned | `docs/protocol.md`, `docs/VERSION_PLAN.md` |
| Private root composition | Count-hiding opaque realm manifests compose compartment roots; keyed nonce-bound handles have collision refusal and signed rotation, scoped proofs disclose no unrelated compartments, and placement remains endpoint-local | Planned | `docs/protocol.md`, `docs/VERSION_PLAN.md` |
| Authoritative time and revocation | Monotonic signed statements, append-only consistency proofs, governed authority keys, quorum/diversity policy, private requests, and offline freshness bounds support expiry and revocation without trusting local wall clocks | Planned | `docs/protocol.md`, `docs/VERSION_PLAN.md` |
| Offline aggregate quotas | Signed escrow rights support offline admission; expiry uses authoritative causal/checkpoint time and revocation evidence, retirement requires surrender, an acknowledged spent root, explicit cutoff, or rights burning, while overdraw ratification creates new history and private quota metadata remains encrypted | Planned | `docs/protocol.md`, `docs/VERSION_PLAN.md` |
| Duplicate representative conflicts | Expected-root compare-and-swap, explicit conflict heads, multi-parent resolution, and anti-grinding rules prevent arrival-order or attacker-randomness winner selection | Planned | `docs/protocol.md`, `docs/VERSION_PLAN.md` |
| Compartment movement | Merkle-chunked recursive translation uses typed leaf-equality/container-isomorphism proofs, honest target-only authority attestations, complete neutral-object lifecycle, canonical redacted placeholders, sparse/redacted refusal, source/target/policy CAS, and atomic final commit | Planned | `docs/vault-encryption.md`, `docs/VERSION_PLAN.md` |
| Format admission stops | Private-index, compartment-translation, and erasure-evidence algorithms/formats require independent vectors and model review before implementation or destructive dispatch | Planned | `docs/VERSION_PLAN.md` |
| Pre-sync invariant gate | v0.284.1 composes every sealed-private distributed invariant, malicious manifest publishing, authority/revocation partition, endpoint placement, neutral object, and redacted-placeholder state before live sync | Planned | `docs/VERSION_PLAN.md` |
| Early parser/performance rejection | Security-critical format stops include local fuzz targets and go/no-go latency, memory, proof-size, amplification, and rebuild thresholds before implementation; v0.301.0 remains comprehensive benchmarking | Planned | `docs/VERSION_PLAN.md` |
| Admission prototype isolation | Disposable reference prototypes use experimental bytes, cannot write durable realm data, enter production feature graphs, emit authority, or promise compatibility, and require explicit post-admission promotion | Planned | `docs/VERSION_PLAN.md` |
| Privacy profiles | Machine-readable profiles define measurable size, timing, frequency, access-pattern, filesystem-churn, linkability, padding/batching, cover-traffic, and malicious local-provider leakage and overhead bounds | Planned | `docs/vault-encryption.md`, `docs/VERSION_PLAN.md` |
| Privacy-profile health | Authenticated `Healthy`, `Degraded`, `Unavailable`, and `Recovering` states continuously enforce required capabilities, fail closed for protected traffic, preserve encrypted degraded intervals without retroactive assurance, and avoid public status oracles | Planned | `docs/vault-encryption.md`, `docs/VERSION_PLAN.md` |
| Model reproducibility | Release model artifacts record exact bounds, fairness/delivery assumptions, property classes, reductions, explored states, resources, seeds/configuration, model/tool digests, and completion status | Planned | `docs/VERSION_PLAN.md` |
| Invitation lifecycle | Realm invitations have governed issuance, scoped acceptance, one-time or bounded use, expiry, revocation, supersession, and replay protection | Planned | `docs/VERSION_PLAN.md` |
| Key transparency | Recipient and device keys use canonical authenticated-map inclusion, absence, consistency, checkpoint, monitor, and split-view semantics; private-realm leaves and gossip remain encrypted to authorized monitors | Planned | `docs/VERSION_PLAN.md` |
| Emergency recovery | Threshold recovery follows an end-to-end ceremony that protects shares, advances epochs, and rejects stale authority | Planned | `docs/VERSION_PLAN.md` |
| Redaction propagation | Signed tombstones and distinct `RedactedBody` state keep concurrent history verifiable while preventing event order, sync, repair, receipts, or archival from resurrecting erased encryption instances | Planned | `docs/VERSION_PLAN.md` |
| Local key erasure | Wrapper unlink is never erasure; an independent erasure-unit KEK/key slot or complete wrapping-epoch rotation makes recovered local wrapper remnants unusable | Planned | `docs/vault-encryption.md`, `docs/VERSION_PLAN.md` |
| Destruction evidence | Canonical signed, attested, or authenticated local-agent envelopes bind provider/key epoch, operation, token, request, result, assurance, and checkpoint | Planned | `docs/vault-encryption.md`, `docs/VERSION_PLAN.md` |
| Destruction evidence privacy | Full evidence remains encrypted; blind stores and ordinary diagnostics receive no evidence/provider/key/timing metadata, while disclosure is audience- and purpose-bound | Planned | `docs/vault-encryption.md`, `docs/VERSION_PLAN.md` |
| Erasure state machine | Ambiguous outcomes remain `DestructionUncertain`; permanent ambiguity closes only as non-abortable `ResidualUncertainty`, while `KeysDestroyed` requires evidence for every path | Planned | `docs/vault-encryption.md`, `docs/VERSION_PLAN.md` |
| Blind-storage deletion | Endpoint-scoped opaque storage notices authorize exact ciphertext and receipt supersession without exposing private semantic tombstones | Planned | `docs/vault-encryption.md`, `docs/VERSION_PLAN.md` |
| Mixed-pack redaction | Live records move to a verified privacy-padded replacement with required receipts before an old mixed-content pack is deleted | Planned | `docs/protocol.md`, `docs/VERSION_PLAN.md` |
| Restore admission | Backups, VM snapshots, recovery kits, archives, and air-gapped devices remain restricted until a policy-sufficient current redaction frontier is established; recoverable controlled backup copies block an erasure claim | Planned | `docs/vault-encryption.md`, `docs/VERSION_PLAN.md` |
| Release provenance | Release artifacts, checksums, signed OCI manifests and indexes, SBOMs, and provenance attestations bind to the exact source, signed tag, toolchain, dependency lock, target, and release-gate result | Planned | `docs/VERSION_PLAN.md` |
| Solo release assurance | Maintainer pentest scope expands with cryptographic and trust boundaries; Codex fixes findings and CI failures, records their resolution in the permanent report, and tags only after green pentest, green CI, and explicit instruction | Policy | `docs/release-runbook.md`, `docs/VERSION_PLAN.md` |
| Security boundary documentation | Every changed parser, trust, crypto, persistence, privilege, network, disclosure, recovery, or release-signing boundary updates its threat model and control-map evidence before release | Policy | `docs/VERSION_PLAN.md` |
| Encrypted bundles | Recipient-targeted bundles and blind/split-trust sync modes | Planned | `docs/vault-encryption.md`, `docs/protocol.md` |
| Facts | Confidence bounds and fact kinds | Scaffolded | `sagnir-fact` |
| Events | Bounded command events are separated from authoritative facts | Planned | `docs/causal-memory.md` |
| Fact compiler | Stable facts are derived deterministically from admitted inputs | Planned | `docs/causal-memory.md` |
| Explanation objects | Explanations cite evidence, redactions, and missing facts | Planned | `docs/causal-memory.md` |
| Context packs | Diagnostic and optional AI context is bounded and redacted | Planned | `docs/causal-memory.md` |
| AI boundary | AI may summarize evidence but cannot create authority or override policy | Planned | `docs/causal-memory.md` |
| Blast radius | Local causal traversal for taint and quarantine | Planned | `docs/IMPLEMENTATION_PLAN.md` |
| Bundles | Bundle manifest and protocol metadata | Scaffolded | `sagnir-sync` |
| Rootless container | Podman CLI image scaffold | Scaffolded | `Containerfile` |
| Container digest pinning | Both builds pin the approved tags and digests. Rootless smoke checks current registry digests and tests repeated initialization offline on a mounted scratch project | Active | `scripts/podman_smoke.sh`, `docs/container-image-policy.md` |
| CI security tools | Check upstream archive and reviewed lock digests before each locked installation. Audit the external tool locks after bootstrap. One bounded tool-only warning review is documented separately | Active | `scripts/install_security_tools.sh`, `scripts/audit_tool_lock.py`, [tool builds](supply-chain-security.md#ci-tool-builds) |
| Workspace SBOM | Require an SPDX 2.3 package inventory matching the locked workspace before replacing the output. Not a signed artifact attestation | Active | `scripts/generate-sbom.sh`, `scripts/test_gates.py` |

## Admission Rule

Security-sensitive features do not graduate from planned to active until they
have tests, documentation, failure-mode analysis, and release-gate coverage.
