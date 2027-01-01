# Sagnir Command Design

Status: planning document

The CLI command is `saga`.

Planned command set (see [current commands](#current-commands) below):

```text
saga init
saga status
saga diff
saga world
saga change
saga save
saga seal
saga prove
saga promote
saga undo
saga log
saga why
saga explain
saga trace
saga impact
saga context
saga ask
saga encrypt
saga unlock
saga lock
saga vault
saga bundle
saga sync
saga archive
```

Developer model:

- a realm contains worlds;
- a world contains source state;
- a change modifies a world;
- a seal makes a change revision immutable;
- a proof says whether policy and evidence are satisfied;
- a promotion moves proven state between worlds;
- an event records bounded command behavior;
- a fact records stable admitted evidence;
- an explanation cites facts, objects, policy decisions, missing evidence, and
  redactions;
- a context pack carries bounded evidence for diagnostics and optional AI use;
- a vault protects encrypted realm storage and lock/unlock materialization;
- a sync shares objects, facts, and worlds.

## Workflow Layers

Sagnir exposes both high-level workflows and explicit primitives.

High-level commands are for daily local work:

```text
saga init
saga status
saga diff
saga save --dry-run "message" -- src/session.rs
saga save "message" -- src/session.rs
saga save "message"
saga log
saga undo --dry-run
saga undo
saga why <path>
```

Explicit primitive commands remain available for users and environments that
need direct control:

```text
saga change begin
saga seal
saga prove
saga promote
saga evidence
saga review
```

`saga save "message"` composes intent, sealing and a durable operation in one
local transaction. It advances the permitted draft, never promotes, contacts a
service or turns a denied protected action into an unsigned save. The first
local workflow targets v0.56.0. Undo follows at v0.58.0. Neither is live yet.

- Use `--` to select exact paths, including new files. Without selection use
  only the admitted tracked scope. Never silently include credentials or
  unrelated untracked files. A new project with no selection explains why
  nothing was saved.
- Preview the same selection, base, exclusions, blockers and next action
  without persisting intent or claiming approval. Saving rechecks the plan.
  Keep earlier intent when the message or scope conflicts.
- Treat intent as private, single-line UTF-8 text up to 256 bytes. Provide a
  private input route because command arguments may be recorded. Never use
  the message as a filename or command.
- A successful write says which draft and revision changed and which
  checks actually ran. Denials distinguish missing evidence, unavailable
  providers, resource limits and invalid data. `--json` uses stable,
  versioned fields, deterministic order and the same disclosure rules.
- Preview an inverse before undo. Refuse conflicting edits, preserve all
  immutable history, and never imply that undo recalls published copies.

It must not be implemented as Git-style commit compatibility, and it must not
bypass configured requirements. In a `standard` or `solo` realm it can be a
short daily command. In a `team` or `regulated` realm it must produce clear
denial output when signatures, reviews, tests, or other evidence are missing.

Planned profiles:

- `standard`: strict integrity by default with simple workflow commands;
- `solo`: explicit opt-in for fewer evidence and review requirements;
- `team`: signatures, reviews, and protected worlds;
- `regulated`: strict signatures, evidence, audit, and promotion policy.

## Current Commands

The current CLI supports:

```bash
saga help
saga init --dry-run
saga init
saga version
```

Stateful initialization works on supported Unix systems. Other targets
refuse it before writing. Dry runs describe the layout, not a successful
filesystem security check. See [local store](local-store.md).

It also has stable command-line usage behavior:

- successful commands return exit code `0`;
- runtime failures return exit code `1`;
- unknown commands return exit code `2`;
- unexpected extra arguments return exit code `2`;
- non-Unicode operating-system arguments are rejected with exit code `2`
  without panicking or echoing raw argument bytes;
- help and version output are pinned by golden tests.

## Later Commands

Planned vault commands:

```text
saga encrypt project
saga unlock
saga lock
saga vault status
saga vault scan-leaks
saga vault recipient add
saga vault rekey
saga bundle create --encrypted
```

Future archival commands:

```text
saga archive create
saga archive verify
saga archive restore
saga archive list
```

Archive commands are a future cold-storage idea. They should create compressed
verifiable archive packs and hot archive receipts, not silently erase history.
Strict policies may disable archive pruning or require full archive bodies to
remain available.

Planned memory and explanation commands:

```text
saga why src/storage/wal.rs
saga explain change <id>
saga explain decision <id>
saga explain world <name>
saga op explain last
saga trace change <id>
saga trace world <left>..<right>
saga impact change <id>
saga facts list
saga facts show <id>
saga context build --question "why did this change happen?"
saga ask "why did this change happen?"
```

`saga ask` is a bounded query layer over deterministic facts. It may summarize
selected evidence, but it must cite fact IDs, show missing evidence, and never
approve changes, override policy, or promote worlds.
