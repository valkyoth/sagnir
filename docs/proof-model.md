# Sagnir Proof Model

Status: planning document

A Sagnir proof explains whether a specific change, world, bundle, or release
satisfies integrity, evidence, signature, and policy requirements. There is
no live verifier yet. The scaffold's `ProofReport` can only describe a
non-success. `PolicyDecision` rejects `Allow` with outstanding requirements
but is still just a summary, never permission to act.

Initial proof checks:

- object graph integrity;
- object type separation;
- format version;
- policy epoch;
- crypto epoch;
- required facts;
- verified [signatures](signature-policy.md), not envelope shapes;
- causal links.

Proof output must be deterministic and explain missing requirements without
leaking sensitive internal details.

Bind a future result to the realm, target and action, before and after roots,
frontier, verifier version, policy and crypto epochs, evidence and completed
scope. A bounded structural scan is not a world proof. A limit, cancellation
or missing body means incomplete evidence, not proof of absence. Report
invalid bytes separately. No reusable verifier token, boolean, JSON report,
cache hit or previous successful dry run can authorize a write. Revalidate
the current preconditions and consume the exact admitted result once.
