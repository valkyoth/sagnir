# Sagnir Architecture

Status: planning document

Sagnir is a local-first source-state system.

The architectural layers are:

- `saga`: CLI command.
- `sagnir`: main library crate.
- focused Sagnir crates: core, codec, object, store, worktree, change, world,
  event, fact, memory, causality, query, explain, context, audit, policy,
  crypto, proof, and sync.
- planned Sagnir causal memory layer: events, fact compiler, causal indexes,
  explanation objects, context packs, and evidence-first queries.
- planned Sagnir vault layer: encrypted realms, lock/unlock materialization,
  recipients, compartments, and encrypted bundles.
- `.saga/`: local embedded store in a project worktree.
- Sagnir protocol: proof-carrying bundle and sync protocol.

## Local Store

The local store is not an external database. It is a durable embedded store
inside `.saga/`.

Durable rules:

- objects are immutable;
- world states are immutable;
- facts are append-only;
- admitted events are append-only;
- operations are append-only;
- indexes are rebuildable;
- aliases are mutable pointers to immutable states.

## Trust Boundary

Every parser and verifier treats local bytes as untrusted. A copied repository,
sync bundle, object pack, WAL frame, or policy file may be malicious.

Verification happens before durable acceptance.

`WorktreePath` classifies text only. Worktree I/O must operate on retained
root and target handles, check identity and containment at the point of use,
and reject substitution. Neither a string nor a detached symlink-check
token can confer access. A display path returned from initialization is not
reusable store authority.

Change titles are human text, not path or world names. Keep their exact bytes
for attribution, treat them as untrusted display input and redact them,
names and paths from debugging output. Diagnostics, including a proof report
or a policy summary, cannot authorize a transition. See the
[proof model](proof-model.md).

Encrypted realms add another trust boundary: while locked, Sagnir storage is
encrypted; while unlocked, plaintext may exist in the worktree and external
tool caches. Sagnir must make that distinction visible.
