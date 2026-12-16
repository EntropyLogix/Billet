# Handoff: B159, round 16

## Summary

A sealed new-file journal now records the identity of each staged file
before publish. A missing stage removes a new target only when the target
is that same file. A late foreign file or directory stays in place when a
rollback or recovery stops or fails. New tests stop rollback after the new
target's stage unlink and stop recovery at the same point. A new test
covers a `staged` journal with a late foreign file.

## Changes

- `src/loop/navigate/batch.rs`: `FileIdentity` for each new target is
  stored in the sealed manifest before publish. The reader accepts the new
  3-field phase group and keeps the old 2-field `staged`/`sealed` and older
  journal forms. Sealed rollback removes a target only when its stage is
  gone and its identity matches the staged file. A journal without stored
  identity keeps the old rule and refuses non-regular paths. `check`
  rejects identity keys outside `new_writes`.
- `tests/cli/loop_navigator_fault.c`: pause after `unlink`/`unlinkat`
  removes a target stage file, and pause after the first active-slot
  rename.
- `tests/cli.rs`: new tests for interrupted rollback and recovery with
  non-empty file, empty file and directory at `history.md` and
  `.state.json`; new test for a `staged` journal with a late foreign file.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: stop during failing command rollback after target stage unlink | `tests/cli.rs:41934` runs both targets, non-empty and empty foreign files, and foreign directories. For the rollback stop (`:42002`) it pauses at the write-time check, writes the foreign path, resumes, waits for the post-unlink pause, kills, and checks an active journal remains. |
| D1: stop during recovery read after earlier stop | `tests/cli.rs:41970` kills `remove` at the write-time check, then runs `show chapter general` with `BLT_TEST_NAV_PAUSE_UNLINK_AT` (`:41985`), waits for the pause after stage unlink, kills, and checks the active journal remains. |
| D1: two reads keep foreign files or directories and restore old tree | `tests/cli.rs:42021` reads twice; checks exact trees with non-empty, empty and directory entries (`:42029`), no stage leftovers (`:42030`) and no journals (`:42035`). `.state.json` reads refuse with the foreign-file message (`:42024`). |
| D1: identity proof in sealed journal | `src/loop/navigate/batch.rs:97` writes phase, new targets and identities; `:1512` records stage identities before sealing; `:1587` removes a new target only when the stage is gone and `path_identity` matches (`:1592`, `:1722`, `:1733`). Missing stage is no longer proof. |
| D1: old journals and old staged/sealed format | `src/loop/navigate/batch.rs:607` reads the new 3-field group first, `:643` reads the old 2-field `staged`/`sealed` group, and `:676` onward keeps old Created, Marked, Linked and older fields. Existing tests `loop_navigator_remove_keeps_files_added_after_planning` (`tests/cli.rs:41670`) and `loop_navigator_recovers_old_marked_journal` (`tests/cli.rs:42105`) pass. |
| D1: fresh 1.5.x writes need no hard links or no-replace rename | Both new stop tests set `BLT_TEST_NAV_NO_LINKS=1` and `BLT_TEST_NAV_NO_NOREPLACE=1` (`tests/cli.rs:41965`, `:42059`). Existing `loop_navigator_publishes_new_files_without_links` (`tests/cli.rs:42169`) passes. |
| D2: staged journal with foreign file | `tests/cli.rs:42047` stops after first active-slot rename (`:42061`), asserts one active journal and no note stage files, writes `foreign bytes\n` at `history.md` or `.state.json`, kills, then checks two reads, exact tree, no leftovers and no journals (`:42080`). |
| D2: staged phase mutant fails test | Changed `src/loop/navigate/batch.rs:101` `"staged"` to `"sealed"`, ran `cargo test --offline --locked --quiet --test cli loop_navigator_recovers_staged_journal_with_late_foreign_file`: failed at `tests/cli.rs:42088` because `history.md` was removed. Reverted the change. |
| Fault shim hooks | `tests/cli/loop_navigator_fault.c:205` pauses after active-slot rename; `:280` matches `<target>.tmp.<6 chars>` after unlink; `:291` and `:301` wrap `unlink` and `unlinkat`. |
| Navigator regression tests | `cargo test --offline --locked --quiet --test cli loop_navigator_`: 66 passed, 0 failed. |

## Contract notes

None listed in the role header. D1 and D2 enforce the existing contract
rules on foreign files and recovery. No contract update.

## Checks run

- `cargo fmt --all -- --check` and `git diff --check`: exit 0.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`:
  exit 0.
- `cargo test --offline --locked --quiet`: exit 0; 13, 44, 524 and 22 tests
  passed, 1 ignored.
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
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff a9fd59cad399 untracked 5cb30ebff89b
