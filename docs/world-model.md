# Sagnir World Model

Status: planning document

A world is first-class source state with policy and proof context.

World kinds:

- local;
- draft;
- review;
- staging;
- production;
- audit;
- simulation;
- agent.

A world can have multiple concurrent heads. It carries policy, accepted and
quarantined changes, causal parents and promotion requirements. A name resolves
to the entire admitted frontier, never just the last writer.

Keep the local draft cursor separate from the signed frontier. Saving an
immutable local candidate can record intent and an operation without claiming
a signer, review or promotion. Do not silently use this route when a protected
write is denied. Admission of a draft is a new signed transition that checks
the exact candidate, current parents, frontier and policy. Preserve the
original unsigned history.

Promotion moves proven state between worlds. Promotion preflight must expose
deterministic categories without mutating aliases. Revalidate at commit and
refuse stale preconditions rather than overwriting a concurrent head. Switching
the materialized view is separate from changing the frontier.
