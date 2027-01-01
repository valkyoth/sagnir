# Sagnir Local Store

In v0.10.1, `sagnir-store` owns the portable formats and `sagnir-store-fs`
owns initialization for local callers. Its public initializer accepts a root,
validates it, and performs all writes through retained directory handles.
The returned path is for display. The library exposes no raw metadata writer.
Unix success requires syncing the completed store and then its parent under
the initialization lock. Retry repeats both syncs after metadata validation.
Unix admission opens the supplied project directory before resolving its
canonical path and requires effective-user ownership. Attachment checks
reopen that canonical path without following symlinks and compare directory
identities, including after the final parent sync. A later rename can still
invalidate the display path after initialization returns.

## Current Initialization Contract

The following includes unreleased hardening after v0.10.1. It does not change
the on-disk format. The CLI and daemon open `.` before computing the canonical
display path. Initialization inside a case-folded `.saga` component, including
via a canonical alias, is refused. Future persistent operations must retain
the verified root and store handles, never reopen the returned display path.

A Sagnir project stores local state under `.saga/`.

Current layout:

```text
.saga/
  FORMAT
  init.lock
  config.toml
  realm.toml
  objects/
  wal/
  indexes/
  worlds/
  changes/
  facts/
  ops/
  keys/
  policies/
  projections/
  tmp/
  locks/
```

Initialization:

- `saga init --dry-run` prints the planned layout and writes nothing;
- on Unix, `saga init` creates `.saga/` and required subdirectories through
  the admitted handle-relative backend;
- on non-Unix targets, stateful `saga init` refuses unsupported roots before
  resolving or writing to the supplied path; `saga init --dry-run` remains
  available while the native Windows backend is completed;
- `.saga/FORMAT` contains `sagnir-format = 1`;
- `.saga/realm.toml` contains a cryptographically random, nonzero, 256-bit realm
  ID in canonical lowercase text form;
- `.saga/config.toml` starts with the strict `standard` profile, `lazy-cone`
  verification metadata, and a `512MiB` memory budget;
- configuration admits only the explicit `standard`, `solo`, `team`, and
  `regulated` profiles;
- verification metadata admits only `bounded-batch`, `lazy-cone`, and
  `full-world`, with optional bounded memory, parallelism, entry, and reference
  controls;
- memory budgets range from `16MiB` through `1TiB`, and explicit parallelism
  ranges from 1 through 256 workers;
- FORMAT, realm and config files are written through owner-only temporary
  files, synchronized and published only if the destination is absent.
  Linux, Android and Apple targets request exclusive rename. Other Unix
  targets create an exclusive hard link and unlink the staging name. A crash
  leaving both links blocks admission. Unsupported publication semantics stop
  initialization. Each successful publication syncs the store directory;
- `.saga/` directories are owner-only on Unix systems;
- `.saga/FORMAT`, realm metadata, and config metadata are read with bounded
  fixed-size buffers that continue across short reads and reject trailing
  bytes beyond the admitted limit;
- every existing store directory must be a real directory. Retain all
  twelve required directory handles through publication and final sync,
  checking the visible identities without following symlinks, effective-user
  ownership and owner-only permissions before and after the operation.
  Running out of file descriptors fails initialization;
- format, realm, config, and init-lock paths must be singly linked regular
  files owned by the effective user. Group or other write bits are refused.
  Check existing entries without following links before opening, then check
  the opened file independently and compare identities;
- Unix initialization canonicalizes the root, opens each root component with
  no-follow semantics, retains the opened `.saga/` directory handle, and
  resolves directory creation, file opens, cleanup, permission changes,
  renames, and directory sync relative to that handle;
- replacing the visible `.saga/` path after it is opened cannot redirect the
  active initialization transaction, and attachment verification prevents the
  detached transaction from reporting success;
- existing Unix store directories and files must be owned by the effective
  user running `saga init`;
- each temporary metadata file remains open through publication, and its device and
  inode identity must match both the visible temporary entry and committed
  destination;
- `.saga/init.lock` uses a non-blocking operating-system file lock to serialize
  callers. Attachment checks compare the visible lock's device, inode and link
  count against the held lock. After the final sync the format, realm ID and
  parsed configuration must still match the admitted values;
- a newly created lock file records diagnostic PID metadata, but existing
  content is never rewritten and does not determine ownership. Explicitly
  [unlock](https://doc.rust-lang.org/stable/std/fs/struct.File.html#method.unlock)
  after final validation, and attempt unlock on early returns. A concurrent
  spawn may briefly hold a duplicate. On a crash, the operating system
  releases the lock when the last descriptor for that open file is closed;
- stale format, realm and config staging files may be removed on retry.
  Inspect all three before removing any. Keep the handles and recheck each
  identity, owner, link count, type, write permissions and size limit before
  unlinking. An unexpected entry stops the retry. Cleanup is not atomic across
  files, and a reserved staging name is not a safe place to keep a backup;
- running init again against a valid layout is allowed;
- ordinary init never assigns an identity to a format-only store or a
  preexisting directory layout without metadata. A fresh setup obtains
  randomness before creating required directories or publishing FORMAT.
  An idempotent retry does not request new entropy;
- only [explicit adoption](#empty-v09-stores) initializes a confirmed
  empty v0.9.0 store without changing its format marker;
- unexpected existing `.saga/FORMAT` content fails closed.

Canonical default config:

```toml
format = 1
profile = "standard"

[verification]
mode = "lazy-cone"
memory_budget = "512MiB"
```

The v0.10.0 metadata parser accepts a deliberately narrow canonical TOML
subset: root `format` and `profile` fields plus one `[verification]` table.
Unknown tables, unknown fields, duplicate fields, escaped strings, invalid
units, oversized files, and out-of-range values fail closed. This keeps the
`no_std` parser allocation-free and makes the persisted representation
deterministic. Metadata assignments allow spaces and tabs around fields and
LF or CRLF line endings. Unicode whitespace, bare carriage returns and leading
zeroes in decimal numbers are rejected. Canonical writers measure the entire
record before writing, leaving short output buffers unchanged.

The configured profile and verification mode are metadata only in v0.10.0.
Live chunked, lazy-cone, and full-world execution is introduced by the later
local fsck release. Profile-to-policy enforcement is introduced by the later
policy release. This release does not claim either path is active.

## Empty v0.9 Stores

Only if you independently know this is a project initialized with v0.9.0
that **never had a realm identity**, back up the complete project, keep
other writers stopped, and run:

```text
saga init --adopt-empty-v0.9
```

This assigns a **new** identity and the default configuration. It does not
recover an identity, restore policy or prove the old software version. The
shared store requires an existing valid FORMAT, all twelve empty required
directories, no realm or config and no staging files or unknown entries.
Normal lock and ownership checks still apply. The option cannot be combined
with other arguments. A second adoption fails; use ordinary `saga init` to
validate the result. The library exposes `adopt_empty_v0_9` separately;
`sagad init` cannot opt in on behalf of an operator.

## Metadata Recovery

`saga init` refuses one missing member of the realm/config pair, missing
FORMAT with metadata present, and malformed metadata. This includes a crash
between the two publications. Neither temporary files nor lock contents
authorize repair. Directory setup, lock acquisition and publication are not
a single all-or-nothing transaction.

**Format 1 limitation:** losing both metadata files can leave a layout
indistinguishable from an empty v0.9 store. Ordinary initialization refuses
it, even if FORMAT is also missing but required directories remain. Do not
use adoption for recovery. If all traces of a previous layout are gone, no
local check can distinguish loss from a new project. Even a failed init may
restrict permissions or create the lock. These checks do not protect against
a malicious process with ongoing access as the same user, or prove that a
well-formed file is authentic.

Until a dedicated repair command is implemented:

1. Copy the complete worktree and `.saga/` directory before changing anything.
2. Restore `.saga/realm.toml` from a trusted backup. Do not delete it to make
   `saga init` generate a different realm identity.
3. Restore the matching `.saga/FORMAT` and `.saga/config.toml` from a trusted
   backup. Never replace a missing team or regulated profile with defaults.
4. Verify the expected identity and policy against independent records. With
   no trusted copy, preserve the original and stop. A genuinely new, interrupted
   first setup can start again in a separate empty directory.

The planned local fsck release must provide a non-mutating metadata repair plan
before any automated repair command is admitted. Repair must never change a
realm ID or weaken profile metadata without explicit operator confirmation and
an append-only operation record.

## Planned WAL Recovery

- committed WAL transactions are replayed;
- incomplete transactions are ignored;
- every WAL frame header carries a CRC-32c checksum over the frame kind,
  transaction ID, and payload for crash-corruption detection before replay;
- checksum failure aborts recovery instead of silently skipping the frame;
- CRC-32c is not adversarial tamper detection; encrypted realms must add a
  keyed MAC over each frame when vault keys are available;
- missing indexes are rebuilt;
- aliases must point to existing immutable states.
