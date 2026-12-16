# Handoff: B159, round 07

## Summary

Fixed D1-D3 from round 06. No contract change. The code is not committed.

## Changes

- Chapter close, remove and rename now refuse if `current.md` cannot be read. A missing marker means `general`. Marker writes stay in the same batch as the edit.
- Accept a linked checkout's own `core.worktree` path. It does not set the main checkout path. Keep the refusal for a bare or unclear main checkout.
- Match named Git character classes in include rules without running Git.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract 1 | `tests/cli.rs:40915,42558,43250`: close and reopen each kind, hide notes under a closed parent, show the history hint, select `general`, and leave files as they were on reads and refusals. D1 covers marker read errors. |
| Contract 2 | `tests/cli.rs:41215,41376`: set and change a topic summary, keep decision numbers and dates in views, find only matches, and refuse two open decisions in one chain even after a link is removed. |
| Contract 3 | `tests/cli.rs:41419,41509,41542,41764,41861,42952,43044,43552,43804`: remove each kind with one fixed last line and no Git call, with or without Git, with `BLT_DIR`, and from a linked checkout. Keep foreign files, both registries and both Git indexes. |
| Contract 4 | `tests/cli.rs:38791,41938,42715,43141`: move and rename keep note data and track the current chapter and thread links. An old done thread can move to an open topic and then reopen. Refused edits do not write. |
| Contract 5 | `tests/cli.rs:42088,43211`: pause holds across calls, allows reads and removal, and blocks writes before target checks. A failed `place` keeps the path and pause. |
| Contract 6 | `tests/cli.rs:42468,42508,42599,43141,43280,43431`: new notes do not reuse numbers after close, remove, rename or a whole-topic move. |
| Contract 7 | `tests/cli.rs:42715,42889`: a late write error or a stop before commit leaves the old notes. Recovery after commit keeps the new files and clears the journal. |
| Contract 8 | `tests/cli.rs:42212,42378,43250,43280,43338`: 1.5.x reads do not write or show stale counts. Edits keep old numbers, text, dates and move links. |
| Contract 9 | `tests/cli.rs:19739,39489` and `tests/snapshots/loop/navigate/` check the command forms, role text, guide and views. |
| Contract 10 | See Checks run. |
| D1 | `tests/cli.rs:42638`: a forced marker read error gives exit 2, names `current.md`, prints no success and leaves the whole notes tree unchanged for each of the three edits. Start then shows `zed` open and current. A readable marker follows rename or selects `general` on close or remove. With no marker all three edits work and keep `general` current. Before the fix close exited 0 with the read error. |
| D2 | `tests/cli.rs:43804,43972`: with linked `core.worktree` set to its own path, `show api` reads main and `remove` deletes the named main row with the fixed last line. A linked setting that names main refuses with no edits. No Git call, branch notes change, registry change or Git index change. The bare and `BLT_DIR` tests still pass (`tests/cli.rs:42952,41542`). |
| D3 | `tests/cli.rs:43944`: a nonmatching `[[:digit:]]` include does not block removal. A matching `[[:alpha:]]` include sets `core.bare` and removal refuses without edits. Git gives the same match results; the shim records no Git call from `remove`. Branch notes, both registries and both indexes stay the same. Before the fix the nonmatching include blocked removal. |

## Contract notes

None listed for this round.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check` and `git diff --check`: exit 0.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet` and `cargo +1.89 test --offline --locked --quiet`: 597 passed, 1 ignored on each. The CLI suite had 518 passed, 1 ignored on each.
- Tested on Linux with Git 2.43.0. Windows, other Git versions and file systems that ignore case were not checked.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 0c47542f2395 untracked 8d2db03267eb
