# Handoff: B159, round 15

## Summary

New note files are staged at their planned temporary paths with create-new
and published by a checked rename. A stop after the rename removes the file
because its stage is gone. A stop before the rename keeps any foreign target
file and removes only the batch stages. Old journal forms still recover.

## Changes

- `src/loop/navigate/batch.rs`: all writes, including new note files, are
  staged at their planned `.tmp.` paths. Before publish, a sealed journal
  replaces the active journal; publish checks that a new target is absent and
  renames the stage into place. Recovery of a staged journal touches no new
  targets; recovery of a sealed journal removes a new target only when its
  stage is gone. The journal adds `staged` and `sealed` phases and keeps the
  old Created, Marked, Linked, 5-field and 7-field readers. The per-file
  journal update is gone.
- `tests/cli/loop_navigator_fault.c`: pause before the active slot
  replacement, after a target rename, and at the post-seal write-time
  existence check. The shim counts active-slot renames.
- `tests/cli.rs`: the late-file test pauses at the write-time check. The new
  test `loop_navigator_recovers_stops_around_new_note_files` covers stops
  after `history.md` and `.state.json` appear, stops before the active slot
  replacement, and stops before the create with an empty foreign file at each
  path. Reads and recovery leave the whole old tree with no journal or stage
  files.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: stop after creating `history.md` or `.state.json` | `tests/cli.rs:41797` stops just after the rename of each final path (`:41846`), checks no success output, two `show chapter general` reads with the exact old tree, no journal or stage files, then a successful `remove thread zed.T10`. `src/loop/navigate/batch.rs:1384` seals the journal before publish, `:1397` checks absent targets, `:1402` renames stages, and `:1448` removes a new target only when its stage is gone. |
| D1: stop before a new journal slot replaces the active slot | `tests/cli.rs:41859` stops before both active-slot renames (`:41867`), checks the journal count and that no new target exists, then two reads restore the exact old tree with no leftovers and the same remove succeeds. `src/loop/navigate/batch.rs:1410` writes and renames the sealed slot; `:1447` leaves new targets alone for a staged journal. |
| D1: stop before create with an empty foreign file | `tests/cli.rs:41886` pauses at the post-seal write-time check for each path (`:41900`), writes an empty foreign file and stops. The kept foreign file and exact expected tree are checked twice with no journal or stage files; `.state.json` read refusal and history read success match the foreign file. `tests/cli.rs:41670` keeps the non-empty foreign refusal, late failure and stop checks using the same check pause at `:41705`. The race after the write-time check by a writer without the notes lock stays out of contract scope. |
| D1: first 1.5.x edits need neither hard links nor no-replace rename | `tests/cli.rs:41998` runs `decide`, `pause` and `remove thread` with `BLT_TEST_NAV_NO_LINKS` and `BLT_TEST_NAV_NO_NOREPLACE`. The new stop test sets both at `:41843`, `:41864`, `:41897`. Publication uses create-new at the staged path and ordinary rename. |
| D1: old journal recovery | `tests/cli.rs:41934` converts the active journal to the old marked form and checks recovery; `tests/cli.rs:41670` keeps the old hard-link journal conversion and recovery. `src/loop/navigate/batch.rs:600` reads the new phase form and `:611` to `:669` keeps the old journal forms. |
| D1: late failure, removal checks and other regression checks | The full navigator suite passed, including late failure after `history.md`, stop and recovery on rename and remove, foreign replacement files, linked lookup and all contract views (`tests/cli.rs:41560,41609,41670,43350`). |
| README gates | `cargo fmt --all -- --check`, `git diff --check`, `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`, `cargo test --offline --locked --quiet`, `cargo +1.89 test --offline --locked --quiet` and Windows target checks all exited 0. |

## Contract notes

None listed in the role header. D1 enforces the existing rule that a stopped
write restores the old files before commit. No contract update.

## Checks run

- `cargo fmt --all -- --check` and `git diff --check`: exit 0.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`:
  exit 0.
- `cargo test --offline --locked --quiet`: exit 0; 13, 44, 522 and 22 tests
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
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 5b7d8abc00e1 untracked 5cb30ebff89b
