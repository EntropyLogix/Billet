# Architecture: B264

## Goal

Keep a navigator lock bound to the directory object that it locked. If that
object is removed and a new directory is made at the same path, retry with the
new object before reading or writing notes and loop settings.

## Decisions

- `DirLock` records a stable identity of the directory object it locks. On
  Unix this is the device and inode from the open directory handle. On Windows
  use the volume and file ID from a directory handle through the existing
  Windows system layer. The named Windows mutex remains the inter-process
  lock. The identity is not a path string or a fresh path metadata value.
- `Scope` keeps the identity with its lock. `Scope::current_dir` returns true
  only when the selected directory is still a real directory with that same
  identity. A missing directory, a replacement at the same path, and a
  changed link all return false.
- `Scope::open` selects a directory, acquires its lock, and validates both the
  selection and identity. If the selected path disappeared while opening, or
  if the path now names another directory, it drops that lock and selects and
  locks again. It retries only the transient missing-path cases. Permission,
  invalid-path and other existing errors keep their current error behavior.
- A scope alias made from a held scope is allowed only while the held scope is
  current. This covers `place_notes` and referenced loop-file scopes, so a
  stale held lock cannot be reused just because its path string matches.
- Existing retry boundaries are the state boundary. After notes recovery
  makes the loop-file scope stale, `settings_stale` returns `Setup::Retry`.
  The outer command drops the old `Nav`, reacquires the scope, and rereads
  `loop.json` before any setting is written. The same rule applies while
  loading and recovering the loop file. Data read before the replacement is
  discarded, so a concurrent project's setting is merged from the new file
  rather than overwritten by an old in-memory value.
- Keep slot names, journal formats, lock ordering and the notes transaction
  protocol unchanged. The change is limited to directory identity and the
  retries around `Scope` acquisition and validation.

## Approach

Add a platform-neutral directory identity to `DirLock` and implement its
capture in the Unix and Windows lock backends. Compare that identity in
`current_dir`, validate it after every lock acquisition, and make held-scope
reuse use the same check. Handle a directory disappearing between `select` and
the lock open by returning to the selection loop. Leave the existing
`Setup::Retry` path responsible for throwing away stale loop-file data.

## Affected code

- `src/loop/navigate/batch.rs` for `DirLock`, platform identity capture,
  `Scope::open`, `Scope::current_dir` and held-scope reuse.
- `src/loop/navigate.rs` for the existing stale-settings retry and its loop
  file reload boundary, only where the new identity result requires a small
  adjustment.
- `tests/cli.rs` for replacement and concurrent shared-setup regressions.
  Use the existing navigator child and fault helpers where they provide a
  deterministic pause, and add assertions for both projects' loop settings.
- `tests/cli/loop_navigator_fault.c` only if a new deterministic pause is
  needed for the same-path replacement. Keep the helper test-only and
  platform-gated as it is today.

## Steps

1. Add directory identities to both lock backends and make scope validation
   compare identities, including held-scope aliases.
2. Retry selection after a missing-path open and after an identity mismatch,
   without changing non-transient errors.
3. Add regressions for replacement at the same path and for concurrent runs
   during recovery. Prove that all runs exit 0, both navigator settings remain
   in `loop.json`, and no transaction journals remain.
4. Run formatting, clippy with warnings denied, and the full test suite on
   Unix, macOS and Windows.

## Risks and open questions

- Windows directory identity needs a handle opened with directory semantics
  and compatible sharing flags. It must not accidentally prevent the recovery
  that the lock is meant to coordinate. Preserve the current mutex behavior
  and verify the full test suite on Windows.
- Identity checks close the select/open gap but cannot make an unlocked
  external filesystem change atomic. Keep the existing scope checks at the
  recovery retry boundary and do not broaden this issue into a new locking
  protocol.
- A stale scope must never write the `loop.json` value it read before
  recovery. The replacement regression must fail if either project's setting
  is absent, proving that the reload boundary is effective.
