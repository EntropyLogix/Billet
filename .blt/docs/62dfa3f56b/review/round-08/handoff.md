# Handoff: B159, round 08

## Summary

Fixed D1 and D2 from round 07. No contract change. The code is not committed.

## Changes

- A whole path part of two or more stars can match across slashes, also at the end of a pattern. One star stays in one part. `remove` still runs no Git.
- CLI tests remove all four kinds of closed notes, including child notes hidden by a parent. The same commands give the same output with and without a notes commit.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract 1 | `tests/cli.rs:40915,42659,43351`: close and reopen each kind; check index and start rows, history hints, notes hidden by a parent and the switch to `general`. Check refused edits and that reads leave the notes unchanged. |
| Contract 2 | `tests/cli.rs:41215,41376`: set and change a topic summary; keep decision numbers in show, history and search; find only matches. Check literal `--replaces`, close the old choice on replace, and refuse reopen even with a closed parent or a removed link in the chain. |
| Contract 3 | `tests/cli.rs:41419,41509,41610,41643,41865,41962,43053,43145,43653,43905`: remove open and closed notes with exact rows and one fixed last line. Check `general`, the current chapter, foreign files, Git-free lookup, `BLT_DIR` and linked checkouts. See D1 and D2 for the new checks. |
| Contract 4 | `tests/cli.rs:38791,42039,42816,43242`: move and rename keep note data and update the current chapter and thread links. Check refusals and that an old done thread can move to an open topic and reopen. |
| Contract 5 | `tests/cli.rs:42189,43312`: pause holds across calls; reads and all remove forms work; blocked calls give the resume hint and leave files unchanged. A refused `place` keeps the path and pause. |
| Contract 6 | `tests/cli.rs:41419,42569,42609,42700,43242,43381,43532`: new notes do not reuse numbers after close, remove, rename, or a whole-topic move. |
| Contract 7 | `tests/cli.rs:42816,42990`: fail after a note path changes, with no success output and all old files intact after undo. Recover stopped rename and remove; keep the new files after commit. |
| Contract 8 | `tests/cli.rs:42313,42479,43351,43381,43439`: use 1.5.x notes without writes on reads; ignore stale counts and keep old text, dates, numbers and move links on edit. |
| Contract 9 | `tests/cli.rs:19739,39489` and `tests/snapshots/loop/navigate/`: check usage, role text, the Navigator guide and views. |
| Contract 10 | See Checks run. |
| D1 | `tests/cli.rs:43905,44072`: `**`, `***` and `****` load the bare include in the middle and at the end, as Git does. Each remove refuses with exit 2 and no stdout. The Git shim logs no calls; both notes trees, registries and indexes stay the same. A single `*` does not match across slashes. The named class checks still pass. Before the fix the `***` case removed the note and exited 0. |
| D2 | `tests/cli.rs:41509`: find and history show the rows before remove. After remove, open views, history and `find` no longer show the notes or their children. The same four commands return the same exact rows with and without a notes commit. There is one fixed last line, no note text and no Git footer. |

## Contract notes

None listed for this round.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check` and `git diff --check`: exit 0.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet` and `cargo +1.89 test --offline --locked --quiet`: 598 passed and 1 ignored on each toolchain, with 519 passes in each CLI suite.
- Checked on Linux. Did not check Windows, other Git versions or file systems that ignore case.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff cb1b54e83e78 untracked 8d2db03267eb
