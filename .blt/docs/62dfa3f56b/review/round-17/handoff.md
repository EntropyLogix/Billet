# Handoff: B159, round 17

## Summary

A failed ID read during sealed rollback now reports a recovery error
and keeps the active journal. A missing path, non-file or known foreign
ID still needs no deletion. A new test stops a first 1.5.x `remove`
after it publishes a new file, forces one `statx` error on that path in
`show chapter general`, checks the read refuses with the active journal,
and checks that two reads without the fault restore the exact old tree
with no stage files or journal.

## Changes

- `src/loop/navigate/batch.rs`: sealed rollback reports ID read errors
  with `at_path` and keeps the active journal. The old journal path also
  reports metadata errors other than `NotFound`.
- `tests/cli/loop_navigator_fault.c`: `BLT_TEST_NAV_STATX_FAIL_AT`
  returns `EIO` from `statx` for the named path.
- `tests/cli.rs`: new test
  `loop_navigator_keeps_journal_when_id_read_fails`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: sealed rollback keeps undo on ID read error | `src/loop/navigate/batch.rs:1592` maps `path_identity` errors with `at_path`; `:1576` rollback returns `AtPath`; `:1562` `recover_one` removes the journal only after rollback succeeds. |
| D1: missing path, non-file or foreign ID needs no deletion | `src/loop/navigate/batch.rs:1592` removes only when identity equals the stored ID; `:1730` returns `Ok(None)` for missing path or non-file; `:1598` keeps a non-file, ignores `NotFound`, and reports other errors in the old journal path. |
| D1: stop after publish, ID read error, journal stays | `tests/cli.rs:42047` stops `remove thread zed.T10` on fresh 1.5.x notes with `BLT_TEST_NAV_AFTER_RENAME_AT` for `history.md` and `.state.json` (`:42061`). The read runs `show chapter general` with `BLT_TEST_NAV_STATX_FAIL_AT` (`:42080`), then checks exit 2, the recovery message and the same active journal (`:42082`, `:42092`). |
| D1: two reads without fault restore old tree | `tests/cli.rs:42094` runs two `show chapter general` reads and checks `Topics:`, the exact `nav_files` tree, no leftovers and no journals. |
| D1: fault shim | `tests/cli/loop_navigator_fault.c:220` reads `BLT_TEST_NAV_STATX_FAIL_AT`; `:225` returns `EIO` for the matching path. |
| D1: mutant check | Changed `src/loop/navigate/batch.rs:1592` back to `.ok().flatten()` and ran `cargo test --offline --locked --quiet --test cli loop_navigator_keeps_journal_when_id_read_fails`: failed at `tests/cli.rs:42082`, read exit was 0. Restored the fix. |
| Keep round 15 D1 and D2 | `cargo test --offline --locked --quiet`: all tests passed. Existing tests `loop_navigator_keeps_late_files_when_rollback_stops` and `loop_navigator_recovers_staged_journal_with_late_foreign_file` pass. |

## Contract notes

None listed in the role header. D1 enforces Done when 7 and the
contract rule that a failed write changes no file and can recover.

## Checks run

- `cargo fmt --all -- --check` and `git diff --check`: exit 0.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`:
  exit 0.
- `cargo test --offline --locked --quiet`: exit 0; 13, 44, 525 and 22
  tests passed, 1 ignored.
- `cargo +1.89 test --offline --locked --quiet`: exit 0; same counts.
- `cargo check --offline --locked --quiet --target x86_64-pc-windows-msvc`
  and the same check for `aarch64-pc-windows-msvc`: exit 0. Windows was
  not linked or run.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff ce04b0ee1876 untracked 5cb30ebff89b
Change: 578a65176be2081ec93d0b1bed920e5b8f136b4a
Change base: ca248cf8ca0a6019b5754e08d66aa1587e8d72da
Change tree: 3496bd2fe16c01e3baab3097afe9ece0ecb451ce
