# Handoff: B159, round 06

## Summary

Fixed D1-D3 from round 05. No contract change. The code is not committed.

## Changes

- Match `gitdir/i:` on bytes. Fold ASCII letters and keep the other bytes as they are (`src/loop/issue.rs:698`).
- Accept a normal linked checkout when `core.bare` is not set or `core.worktree` points to the main checkout. Keep the refusal for a bare repo or an unclear path. `remove` still runs no Git command (`src/loop/issue.rs:320`).
- Show an open decision with only its number, original date and text. Keep its replacement link in the notes and in history (`src/loop/navigate/views.rs:464`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract 1 | `tests/cli.rs:40915,42558,43173`: close and reopen each kind, show rows and history hints, hide notes under a closed parent, fall back to `general`, and leave files as they were on reads and refusals. |
| Contract 2 | `tests/cli.rs:41215,41376`: set and change a summary, keep numbers and dates, find only matches, and keep one open decision in a chain after removing a link. |
| Contract 3 | `tests/cli.rs:41419,41509,41542,41764,41861,42875,42967,43475,43727`: remove each kind with one fixed last line and no Git call, including with `BLT_DIR` and from a linked checkout. Keep foreign files, both registries and Git indexes. |
| Contract 4 | `tests/cli.rs:38791,41938,42638,43064`: move and rename keep note data and the current chapter, update move links, and let an old done thread move to a topic and reopen. Refused edits do not write. |
| Contract 5 | `tests/cli.rs:42088,43134`: pause holds across calls, allows reads and removal, and blocks writes before checking targets. Failed `place` keeps the path and pause. |
| Contract 6 | `tests/cli.rs:42468,42508,42599,43064,43203,43354`: removal and rename keep number limits; new threads and whole-topic moves do not use old moved IDs. |
| Contract 7 | `tests/cli.rs:42638,42812`: a late write error or a stop before commit restores all note files. Recovery after commit keeps the new files and clears the journal. |
| Contract 8 | `tests/cli.rs:42212,42378,43173,43203,43261`: 1.5.x reads do not write, stale counts do not show, and edits keep old numbers, text, dates and move links. |
| Contract 9 | `tests/cli.rs:19739,39489` and the navigator prompt snapshots check the command forms, role rules and views. |
| Contract 10 | See Checks run. |
| D1 | `tests/cli.rs:43727`: in `Main-` with U+00E9, an include for `/does-not-exist/**` does not block `remove`. A pattern that folds ASCII and has the same U+00E9 bytes loads the include and refuses as bare. The Git shim records no calls; branch notes, both registries and both indexes stay the same. Before the fix, the first `remove` refused. |
| D2 | `tests/cli.rs:43727`: `show` and `remove` use the same main note with `core.bare` unset or `core.worktree` set to the main path. An explicit different path refuses and changes no notes. The Git shim records no calls; branch notes, both registries and both indexes stay the same. The bare clone and `BLT_DIR` tests still pass (`tests/cli.rs:42875,41542`). |
| D3 | `tests/cli.rs:41376`: after replacing decision 1, closing decision 2 and reopening 1, plain `show` prints the original row with no replacement label and changes no file. After closing 1 again, history gives its close date and names decision 2. Before the fix, the open row still had the label. |

## Contract notes

None listed for this round.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check` and `git diff --check`: exit 0.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet` and `cargo +1.89 test --offline --locked --quiet`: exit 0 on both. The CLI suite on each had 517 passed and 1 ignored.
- Linux with Git 2.43.0. Windows, other Git versions and file systems that ignore case were not checked.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 41e9d198646d untracked ec00214e0402
