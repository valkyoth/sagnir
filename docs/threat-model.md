# Sagnir Threat Model

Status: baseline

Sagnir assumes hostile networks, malicious bundles, copied repositories,
compromised developer devices, stolen signing keys, poisoned dependencies,
corrupt object packs, replayed sync messages, stale remotes, malicious
automation, local plaintext leakage while unlocked, and partial local disk
exposure.

## Protected Assets

- source objects;
- world history;
- sealed revisions;
- local facts;
- policy epochs;
- crypto epochs;
- signatures;
- evidence references;
- local operation log;
- local event log;
- causal graph indexes;
- explanation objects;
- context packs;
- sync bundles;
- key metadata;
- encrypted realm keys;
- immutable private semantic commitments and blinding values;
- private lookup locators and translation mappings;
- locator candidate buckets, semantic reverse indexes, and private duplicate
  equivalence evidence;
- recipient slots;
- compartment metadata;
- encrypted bundle manifests.
- invitation and enrollment lifecycle records;
- key-transparency roots and consistency evidence;
- recovery shares, ceremony evidence, and replacement authority;
- redaction tombstones and `RedactedBody` state;
- opaque blind-storage deletion notices and pre-erasure verification receipts;
- restored backup, VM-snapshot, recovery-kit, archive, and air-gapped state;
- release-signing keys, checksums, artifacts, SBOMs, and provenance statements.

## Initial Threats

- forged object type or digest confusion;
- malicious canonical encoding;
- WAL corruption;
- alias rollback;
- path traversal during worktree materialization;
- detached path checks reused for different files, contradictory policy
  summaries, or diagnostic proof output mistaken for authority;
- forged lines, direction overrides and leaked names or intent in diagnostics;
- symlink traversal outside the worktree or into `.saga/` control data;
- concurrent namespace replacement during privileged local-store operations;
- replaced lock names, competing publications, ambiguous partial metadata and
  loss of identity or configured policy during retry;
- `.saga/` control data accidentally tracked as source;
- forged facts or reviews;
- forged or replayed command events;
- event-to-fact compiler confusion;
- explanation output that hides missing evidence;
- context packs that leak unrelated source, facts, keys, or protected metadata;
- AI summaries being mistaken for authoritative evidence;
- oversized signature or fact payloads;
- harvested ciphertext awaiting future decryption, forged historical claims
  after key compromise, downgraded suites, stripped parameters, untrusted
  providers or carrier credentials substituted for native authentication;
- large valid post-quantum credentials or recipient sets exhausting stack,
  verification time or transfer budgets on constrained devices;
- unauthorized promotion;
- poisoned automation output;
- bundle replay;
- local key disclosure through logs or debug output.
- plaintext left in editor caches, build outputs, language-server indexes,
  shell history, backups, or OS search indexes;
- public object IDs, semantic commitments, logs, proofs, receipts, or metadata
  leaking known plaintext membership in encrypted realms;
- dictionary attacks and cross-compartment correlation against low-entropy
  private content;
- locator equality collapsing distinct independently signed semantic
  commitments or keyed-locator collisions aliasing different plaintext;
- an authorized replica exhausting a locator candidate set through repeated
  blinded duplicates, creating new incarnations, rotating locator epochs,
  replaying quota state, or forcing linear proof/reconciliation work;
- disconnected replicas each remaining below a stale aggregate counter while
  collectively overdrawing actor/device quota at merge;
- replayed, overlapping, or double-spent escrow quota rights admitting
  dependent private identities across partitions;
- governance redistributing rights from a missing replica that spent them
  offline, or retroactively relabeling an overdrawn event as valid;
- quota allocations, spent-right references, conflicts, replica topology, or
  actor/device activity leaking through blind storage or diagnostics;
- malformed authenticated search ranges, excessive tree height, adversarial
  splits, or amplification declarations causing unbounded locator-index reads,
  writes, proofs, or rebuilds;
- valid but history-dependent B+ tree shapes producing different logical roots
  for the same entry set;
- mutable ciphertext placement in logical leaves causing re-encryption,
  repacking, receipt renewal, or relocation to rewrite semantic lookup roots;
- compromise or possession of an index-commitment key being treated as
  authority to publish a new canonical logical root;
- deterministic encrypted index nodes leaking equality, or randomized
  ciphertext/storage IDs being confused with the deterministic private logical
  root;
- one large encoded candidate register turning nominal tree lookup into linear
  proof work or producing non-interoperable roots across implementations;
- concurrent equivalence transitions choosing different future
  representatives, with arrival order or grindable blinded values deciding the
  result;
- corrupt forward/reverse indexes forcing full scans, substitution, or wrong
  ciphertext resolution;
- one semantic commitment's policy-separated encryption instances aliasing,
  overwriting, disappearing from reverse lookup, or consuming the wrong quota
  class;
- encryption-instance ID collision, context substitution, local-counter/UUID
  replacement, or reuse after erasure/reintroduction aliasing distinct
  independently erasable state;
- creation-operation reservation reuse after crash, abandonment, cancellation,
  expiry, clone/rollback, or uncertain outcome, or one reservation authorizing
  two different instance transitions;
- an authorized manifest signer omitting or inventing logical entries while
  signing matching semantic and index roots, or a partial-access recipient
  mistaking signer authority for independently verified global completeness;
- unbounded projection delta chains, oversized replay transcripts, missing
  mandatory rebuilds, or ambiguous "proof" semantics causing verification-time
  and storage amplification;
- projection witnesses merely countersigning supplied roots, sharing one
  administrative operator, multiplying nominal identities, becoming
  unavailable, or equivocating without threshold failure;
- production and witness projection evaluators sharing one implementation bug,
  disagreement being resolved by majority or arrival order, or an evaluator
  fix rewriting roots and signatures that historical actors actually produced;
- canonical logical state being confused with replica/device/endpoint-local
  placement projections, including arrival-order overwrite of another
  endpoint's placement;
- partial-access proofs disclosing other compartment identities, counts,
  locators, names, or authenticated-tree shape;
- opaque compartment-handle collision, cross-epoch correlation leakage, or
  rotation being presented as recall of previously observed relationships;
- local wall-clock rollback, skew, delivery delay, or offline observation gaps
  extending expired quota rights or invalidating provably pre-expiry spends;
- timestamp/revocation authority rollback, split view, equivocation, stale
  staples, compromised keys, missing quorum, privacy-leaking requests, or
  offline verifiers claiming freshness they cannot establish;
- admission prototypes writing durable bytes, entering production feature
  graphs, emitting authority, or accidentally freezing experimental formats;
- privacy profiles claiming timing/access-pattern protection without measured
  bounds, or leaking operation shape through sizes, epochs, key IDs, pack
  offsets, filesystem timestamps/churn, repeated I/O, or disabled/distinguishable
  cover traffic;
- privacy-profile monitors missing a failed cover-traffic, padding, batching,
  clock, queue, or provider capability; prematurely returning to healthy state;
  retroactively upgrading degraded traffic; or exposing health transitions as a
  public activity oracle;
- provider code or dependencies leaking secrets through branches, lookups,
  allocation/error paths, invalid-input timing, accelerator/fallback
  differences, residual copies, or ineffective compiler-optimized zeroization,
  while overstating protection against excluded local or microarchitectural
  adversaries;
- model-check runs using different bounds, fairness assumptions, reductions,
  seeds, timeouts, or incomplete state spaces while being reported as equivalent
  assurance;
- cross-compartment content being treated as a rename and retaining source
  identity, keys, recipients, or policy in the target compartment;
- a recursively moved target tree retaining descendant source-compartment
  references, inheriting source reviews or approvals, or overwriting concurrent
  source/target state through stale CAS;
- a container translation falsely claiming byte equality after child
  commitments changed, omitting a reference mapping, or hiding transformed
  metadata;
- sparse, unavailable, promised, or redacted descendants bypassing recursive
  translation, or partial chunked manifests becoming authoritative;
- complete translation manifests exposing source/target membership, graph
  structure, or shared-subgraph correlation to one-sided recipients or blind
  stores;
- target-only authority attestations being presented as independent
  cryptographic proof of a hidden source relationship;
- malformed compartment-neutral objects bypassing ordinary compartment binding
  or referencing compartment-bound descendants, neutral key-domain confusion,
  or undisclosed cross-compartment linkability;
- redacted placeholders satisfying body, proof, availability, completeness, or
  repair requirements, leaking source identity, or being replaced by stale
  ciphertext;
- recipient removal being mistaken for retroactive access revocation.
- replayed, duplicated, expired, revoked, superseded, or over-scoped
  invitations;
- key-transparency split views, false absence, rollback, or hidden revocation;
- recovery ceremonies that expose shares, retain stale authority, or create an
  unauthenticated second administration path;
- stale peers, archives, receipts, or availability repair resurrecting
  ciphertext after redaction;
- malicious or substituted storage notices deleting arbitrary blind-store
  ciphertext or correlating private content across epochs and providers;
- restored backups or recovery kits reviving old DEK wrappers and superseded
  wrapping keys before current redaction state is observed;
- current-storage rekeying being misreported as erasure while a controlled
  backup still holds a recoverable old wrapper and wrapping key;
- local wrapper unlink or overwrite being misreported as erasure while
  filesystem journals, snapshots, CoW blocks, SSD remnants, or forensic images
  retain a wrapper decryptable by a surviving parent key;
- rollback or key recreation after the erasure state machine dispatches its
  first destructive request in `DestroyingKeys`;
- a KMS, HSM, filesystem, escrow, wrapper, or recovery-share destruction
  succeeding immediately before a crash and Sagnir falsely reporting either
  success or failure without durable evidence;
- unsigned, replayed, downgraded, revoked, compromised, retired-provider, or
  wrong-request destruction evidence satisfying an erasure claim;
- destruction-evidence IDs, provider/key-slot identity, timing/checkpoint, or
  assurance levels leaking through blind storage, logs, telemetry, filenames,
  crash reports, or locked status;
- permanently uncertain destruction accumulating unbounded journals or being
  administratively closed as verified erasure;
- concurrent or causally later events, merge order, replay, receipts, or repair
  resurrecting a redacted encryption instance;
- deletion of a mixed pack before live-record replacement durability and
  required remote receipts are established;
- replacement pack size, lineage, or position mapping revealing which records
  were redacted or survived;
- substituted release artifacts, signatures, checksums, SBOMs, tags, or
  provenance attestations.

## Design Responses

- domain-separated object IDs;
- strict canonical decoding;
- append-only operation and fact logs;
- separation between command events and authoritative facts;
- deterministic fact compiler rules;
- auditable explanation objects;
- bounded context packs with redaction notices;
- AI output cannot create authority, override policy, or promote worlds;
- immutable objects;
- rebuildable indexes;
- deterministic promotion preflight;
- CI verifies both the tool archives and reviewed dependency locks before
  building. Audit each tool graph after bootstrap and keep tool-only warning
  reviews out of Sagnir and fuzz policy. Refuse missing or mismatched SPDX
  inventories rather than substituting metadata or publishing partial output;
- case-folded `.saga` control-path detection;
- symlink resolution required before filesystem I/O accepts tracked candidates;
- canonical restricted-root checks and handle-relative, no-follow Unix store
  initialization prevent `.saga/` namespace replacement from redirecting an
  active initialization transaction;
- effective-user ownership checks, retained root/store identities, attachment
  checks, and temporary/committed file identity checks prevent detached or
  substituted Unix initialization from reporting success;
- exclusive publication, lock attachment checks and pair validation before and
  after initialization. Refuse silent identity recreation on metadata loss.
  Empty format-only stores require explicit adoption based on independent
  knowledge of origin. The layout alone cannot prove it was never assigned an
  identity. Keep the durable completion record in the compatibility contract;
- retain the required store subdirectories and recheck identity, ownership
  and access bits after publication. Reject visible special files before
  opening metadata, then verify the opened handles. These are point-in-time
  checks, not isolation from a process with the same user privileges;
- non-Unix stateful initialization fails closed until a native
  handle-relative backend has hosted security tests;
- lexical worktree validation grants no I/O. Future resolvers must retain
  actual root and target handles and recheck attachment on use;
- reject outstanding obligations with policy allowance and prohibit success
  reports before target-bound verification. No diagnostic is a capability;
- bound single-line change titles, reject terminal and bidi formatting
  controls, redact debug output and treat even valid Unicode as untrusted
  text, not an identifier or evidence of identity;
- bounded signature envelopes;
- crypto-agile metadata;
- exact parameter and size checks now; before live operation enforce the
  [post-quantum public-key policy](signature-policy.md), purpose-separated
  transcripts, independent recovery trust, explicit provider admission,
  bounded aggregate work and honest historical assurance;
- encrypted realm storage;
- random-blinded immutable semantic commitments kept inside the encrypted
  ledger;
- compartment-keyed private locators and encrypted authenticated translation
  mappings separated from ciphertext storage IDs;
- a candidate canonical persistent authenticated locator B+ tree that freezes
  only after unique-representation proof, with committed
  ranges, composite candidate keys, logarithmic proofs, deterministic
  history-independent normalization, bounded amplification, stable logical
  leaves separated from mutable placement, separate logical/encrypted/storage
  identity layers, a dedicated index-commitment key, signed checkpointed root
  manifests, signed escrow quota rights, per-replica and actor/device aggregate
  quota continuity,
  duplicate-amplification detection, authenticated semantic reverse indexes,
  and duplicate-equivalence transitions that preserve old signed identities;
- exact semantic-commitment/encryption-instance composite keys, distinct
  duplicate-identity and instance-fanout rights, and bounded policy-separated
  instance creation;
- context-bound random-nonce encryption-instance IDs with exact replacement
  lifecycle, collision refusal, and signed creation binding;
- durable replica-bound creation-operation reservations with monotonic sequence,
  independent nonce, single exact consumption, authenticated cancellation,
  crash recovery, and permanent non-reuse;
- deterministic semantic-ledger projection with full-rebuild/delta proofs,
  full-view replay, optional threshold witnesses, and explicit partial-access
  completeness trust;
- authenticated replay-certificate semantics, hard delta-chain/work/storage
  bounds, mandatory rebuild cadence, and preserved historical/equivocation
  evidence;
- canonical witness statements distinguishing independent replay from evidence
  validation, with principal/domain independence, Sybil resistance, key
  lifecycle, equivocation evidence, and fail-closed threshold unavailability;
- independently developed projection evaluation and at least one independent
  high-assurance full-replay witness, differential rebuild/delta tests,
  disagreement quarantine, and evidence-preserving signed evaluator migration;
- compartment-scoped logical roots composed through a count-hiding opaque realm
  manifest with partial-access inclusion and consistency proofs;
- keyed nonce-bound compartment handles with collision refusal, signed rotation,
  encrypted translation, and honest residual-correlation accounting;
- canonical logical manifests separated from replica/device/endpoint-local
  placement and reverse-resolution projections with no arrival-order overwrite;
- signed surrender, acknowledged final spent roots, explicit retirement
  cutoffs, uncertain-right burning, and non-retroactive ratification transitions
  for offline quota recovery;
- encrypted scoped disclosure for private quota topology, allocations, spends,
  conflicts, and actor/device activity;
- causal/checkpoint or admitted timestamp-authority expiry for quota rights,
  with late-delivery and offline-observation quarantine rules;
- canonical monotonic time/revocation statements, append-only consistency
  proofs, governed authority key lifecycle, quorum/diversity policy, request
  privacy, and bounded offline freshness;
- provider-specific side-channel profiles with bounded constant-time claims,
  control/data-flow and error-path review, acceleration/fallback equivalence,
  timing regression evidence, secret-copy inventory, zeroization limitations,
  and explicit excluded adversaries;
- authenticated privacy-profile health transitions with continuous capability
  monitoring, protected fail-closed operation, encrypted degraded intervals,
  recovery observation windows, non-retroactive assurance, and non-oracular
  status;
- maintainer pentest scope that expands to cryptographic protocol boundaries
  when those features enter a release, with findings and GitHub CI corrections
  retained in the permanent release report;
- expected-root representative compare-and-swap, explicit conflict heads,
  multi-parent resolution, and prohibition on randomness-derived winner
  selection;
- explicit prohibition on semantic commitments in blind-store metadata, logs,
  public proofs, and public storage receipts;
- lock/unlock materialization;
- recipient key wrapping;
- governed invitation issuance, acceptance, consumption, expiry, revocation,
  and supersession;
- authenticated key-transparency maps with inclusion, absence, consistency,
  checkpoint, monitor, and split-view evidence;
- key epochs and rekey operations;
- signed recursive cross-compartment graph translations with complete descendant
  mappings, typed leaf-equality/container-isomorphism proofs, Merkle-chunked
  resumable manifests, sparse/redacted refusal, temporary GC pins, no reachable
  source identity, source/target/policy CAS, explicit conflicts, new target
  commitments, locators, encryption instances, DEKs, selectors, and target-
  policy checks;
- least-privilege translation disclosure with complete bridges limited to
  cross-authorized/audit actors, minimal target attestations, no source-to-target
  leakage, no blind-store mapping, and separately typed neutral commitments;
- explicit target-attestation semantics as revocable authority assertions rather
  than hidden-source proofs;
- complete neutral key/access/retention/erasure/rekey/recovery lifecycle with
  intentional-linkability disclosure;
- canonical non-content redacted placeholders with encrypted audit provenance,
  no proof/availability role, stale-body refusal, and explicit reintroduction;
- pre-implementation admission stops for private-index, compartment-translation,
  and irreversible erasure formats;
- pre-sync v0.284.1 composed model gate covering multi-instance indexes,
  Byzantine projection publishers, compartment roots, endpoint placement,
  authoritative expiry/revocation, target attestations, neutral objects, and
  redacted placeholders;
- format-local fuzzing and early performance rejection before security-critical
  formats or live sync implementation.
- isolated disposable admission prototypes rejected by production decoders and
  unable to write durable state or enter production release graphs;
- measurable privacy-profile leakage/overhead contracts and malicious local
  storage-provider simulations;
- reproducible model manifests recording exact bounds, assumptions, property
  classes, reductions, explored states, resources, seeds, tool/model digests,
  and completion status.
- threshold-governed recovery ceremony with stale-authority invalidation;
- signed redaction tombstones, distinct `RedactedBody` state, tombstone-first
  anti-entropy, and quarantine of stale ciphertext;
- endpoint-scoped opaque storage notices authorized by separate deletion keys
  without semantic-ledger disclosure;
- restricted restore admission and wrapping-epoch rotation when controlled
  backups could recover old DEK wrappers;
- independently destroyable local erasure-unit KEKs/key slots or complete
  wrapping-epoch rotation and surviving-DEK rewrap when local media could retain
  deleted wrappers;
- durable forward-only erasure phases with pre-dispatch destruction intent,
  canonical signed/attested destruction evidence, per-provider idempotency and
  query handling, explicit `DestructionUncertain`, signed terminal
  `ResidualUncertainty`, and separate local, controlled-copy, remote-
  acknowledgement, and uncontrolled-residual results;
- encrypted destruction-evidence visibility with no blind-store or ordinary
  diagnostic correlators and audience-/purpose-bound minimal disclosure;
- concurrent historical redaction references resolve to `RedactedBody`, while
  authorized reintroduction requires a new encryption instance;
- privacy-padded mixed-pack replacement before old-pack deletion;
- redaction-aware storage receipts, availability repair, and archive restore;
- signed release artifacts, checksums, SBOMs, and provenance bound to the exact
  source, tag, toolchain, dependencies, target, and release gate;
- plaintext leak scanner;
- local proof verification;
- causal impact traversal;
- quarantine state;
- no unsafe code in trusted crates.
