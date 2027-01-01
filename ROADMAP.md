# Sagnir Roadmap

Sagnir should be useful on one laptop before it has to work across a network.
Start with a local draft, keep the reason for a change with its exact contents,
and ask for evidence before moving it into a protected world. No hosted account,
database server or running daemon is required for daily local work.

**Today:** the latest released version is v0.10.1. `saga init` creates local
metadata on supported Unix systems. `saga init --dry-run` works without writing
to disk. There is no live change history, signing, encryption or sync yet.
See [what works today](README.md#what-works-today) for the current tree.

## From First Project To Production

These are targets, not shipped commands or delivery dates. Follow the links
for what must be implemented, tested and refused at each stop.

| Goal | Planned versions | What the user can rely on |
| --- | --- | --- |
| Open a project safely | [v0.10.2](docs/VERSION_PLAN.md#v0102---native-windows-store-initialization) to [v0.11.0](docs/VERSION_PLAN.md#v0110---architecture-and-store-compatibility-contracts) | Native Windows initialization, explicit upgrade and recovery rules, no silent identity replacement. |
| Establish identity | [v0.12.0](docs/VERSION_PLAN.md#v0120---normative-canonical-protocol-specification) to [v0.25.0](docs/VERSION_PLAN.md#v0250---genesis-governance-and-transition-verification) | Canonical objects, verifiable genesis and governing keys. Checking a signed statement does not authorize creating one. |
| Check a local store | [v0.26.0](docs/VERSION_PLAN.md#v0260---canonical-signed-event-envelope) to [v0.36.0](docs/VERSION_PLAN.md#v0360---local-acceptance-policy) | Transaction recovery, offline integrity checks, read-only backup inspection and explicit verification budgets. |
| Inspect edits | [v0.37.0](docs/VERSION_PLAN.md#v0370---byte-preserving-worktree-path-model) to [v0.45.0](docs/VERSION_PLAN.md#v0450---binary-and-large-file-bounds) | Status and diff show what changed, what was excluded and what could not be checked. |
| Try a different world | [v0.46.0](docs/VERSION_PLAN.md#v0460---world-metadata) to [v0.52.0](docs/VERSION_PLAN.md#v0520---replica-retirement-and-causal-compaction) | Preview a switch before changing files. Protect dirty files and recover interrupted operations. |
| Save daily work | [v0.53.0](docs/VERSION_PLAN.md#v0530---change-begin) to [v0.58.0](docs/VERSION_PLAN.md#v0580---undo) | Record intent, seal a local draft, inspect history and undo mistakes without erasing prior revisions. |
| Share a decision | [v0.59.0](docs/VERSION_PLAN.md#v0590---typed-ingest-integration-audit) to [v0.76.0](docs/VERSION_PLAN.md#v0760---promotion-commit) | Authorize signing, verify evidence and promote only the exact state that passed policy. |
| Understand history | [v0.77.0](docs/VERSION_PLAN.md#v0770---local-fact-envelope) to [v0.90.0](docs/VERSION_PLAN.md#v0900---ask-query-scaffold) | Link tests and reviews. Distinguish a local `why` preview from a verified explanation and show missing evidence. |
| Protect a private project | [v0.91.0](docs/VERSION_PLAN.md#v0910---vault-key-hierarchy-and-derivation) to [v0.108.0](docs/VERSION_PLAN.md#v01080---selective-disclosure-proofs) | Optional encrypted storage, lock and unlock, recovery, rotation and controlled disclosure. |
| Package work offline | [v0.109.0](docs/VERSION_PLAN.md#v01090---pack-file-format) to [v0.111.0](docs/VERSION_PLAN.md#v01110---bundle-creation-and-outer-preflight) | Create bundles and check outer integrity. This does not yet admit another person's history. |
| Receive untrusted data | [v0.112.0](docs/VERSION_PLAN.md#v01120---quarantine-reservation-lease-lifecycle) to [v0.282.0](docs/VERSION_PLAN.md#v02820---bundle-import) | Isolate incoming bytes, bound resources through failures and restarts, then verify before import. These receiver controls do not turn local saves into server operations. |
| Connect peers | [v0.283.0](docs/VERSION_PLAN.md#v02830---sync-negotiation) to [v0.295.0](docs/VERSION_PLAN.md#v02950---verifiable-archive-pack-concept) | Authenticated sync, partial clone, optional Git exchange, redaction and availability repair. |
| Prove production readiness | [v0.296.0](docs/VERSION_PLAN.md#v02960---malicious-corpus) to [v1.0.0](docs/VERSION_PLAN.md#v100---production-ready-cli) | Cross-platform tests, crash recovery, performance, rootless Podman and independently verifiable release evidence. |

## The First Daily Workflow

Planned for an already initialized project whose policy permits a local draft:

```text
saga status
saga diff
saga save --dry-run "add login timeout" -- src/session.rs
saga save "add login timeout" -- src/session.rs
saga log
saga undo --dry-run
```

A save never silently promotes or uploads anything. Missing evidence is a
reason to explain the next safe action, not a reason to weaken policy.
A successful local save is not an off-device backup.

All native public-key operations target [post-quantum suites](docs/signature-policy.md)
from first use. Strict integrity is the default even when encryption is off.
Advanced controls are applied at the boundaries that need them.

The [version plan](docs/VERSION_PLAN.md) defines order and exit criteria.
The [implementation plan](docs/IMPLEMENTATION_PLAN.md) explains the design.
The [release runbook](docs/release-runbook.md) keeps the existing solo
maintainer pentest and GitHub workflow.
