# Handoff: B159, round 09

## Summary

`remove` now uses the same project lookup as the other navigator commands.
The separate Git file reader is gone. The code is not committed.

## Changes

- All navigator commands use `issue::locate`. No Git call is made by
  `remove` after lookup. It still lists the removed notes and prints one
  fixed notice, with no `Not committed:` line.
- The CLI tests check the shared lookup, the notes and index files it
  leaves alone, and removal outside Git. The Navigator guide now says
  what `remove` uses Git for.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract 1 | `tests/cli.rs:40916,42449,43030`: close and reopen all four kinds; check start, index, show, history and find. Closing a parent hides its open notes and closing the current chapter selects `general`. Refused edits and reads leave the files unchanged. |
| Contract 2 | `tests/cli.rs:41216,41377`: set and change a topic summary. Show stable decision numbers in the views; find only matches or reports none. Replace closes the old choice; `--` keeps literal text. Reopen refuses when a linked choice is open under a closed parent, even after a link is removed. |
| Contract 3 | `tests/cli.rs:41074,41420,41510,41611,41647,41744,42843`: remove each open or closed kind and its children from the views. Check exact rows and one final notice, with or without a commit. Check `general`, a foreign file, and the switch to `general`. Test outside Git, a submodule, a separate Git dir, and a linked checkout with and without `BLT_DIR`. In the linked test, the Git log for `remove` matches `find` and contains only lookup calls. Both registries, both Git indexes and the other notes tree stay the same. |
| Contract 4 | `tests/cli.rs:38791,41829,42606,42921`: move and rename keep note data and update the current chapter and move links. Check refused targets and that an old done thread can move to an open topic and reopen. |
| Contract 5 | `tests/cli.rs:41979,42991`: the pause holds across calls. Reads and all remove forms work. Blocked calls give the resume hint before target checks and leave both notes and settings unchanged. |
| Contract 6 | `tests/cli.rs:41420,42359,42399,42490,42921,43060,43211`: decisions and threads do not reuse numbers after close, remove, rename or move. A new chapter with a used name keeps its old limit. |
| Contract 7 | `tests/cli.rs:42606,42780`: a failure after a path change leaves no success text and puts the old files back. Recover stopped rename and remove; keep the new files after commit. |
| Contract 8 | `tests/cli.rs:42103,42269,43030,43060,43118`: read 1.5.x files without writes. Old counts do not set the new numbers; edits keep the old text, dates, numbers and move links. |
| Contract 9 | `tests/cli.rs:19739,39489` and the navigator snapshots check usage, role, guide and views. `loop/README.md:713` states the new Git rule. |
| Contract 10 | See Checks run. |
| Round 08 D1-D5 | The new contract drops all five items. They applied to a Git file reader that is now gone. `git diff HEAD -- src/loop/issue.rs src/store.rs` has no output; `src/loop/navigate.rs:1498` calls `issue::locate` with no special lookup. |

## Contract notes

None listed for this round. The 2026-12-16 navigator note sets aside
round 08 D1-D5 and calls for the shared lookup. See Contract 3 and the
D1-D5 evidence.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check` and `git diff --check`: exit 0.
- `cargo test --offline --locked --quiet --test cli loop_navigator_remove`: 6 passed.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet` and `cargo +1.89 test --offline --locked --quiet`: 594 passed and 1 ignored on each toolchain.
- Checked on Linux with Git 2.43.0. Windows and other Git versions were not checked.

## Disputed

None. The test for a bare repository checks refusal when Git reports it
as bare. The old test set `core.bare=false` in the linked checkout; that
made Git omit the `bare` entry. The shared lookup uses what Git reports.

## Unrelated problems recorded

B167: archive copies `config.worktree` directly (`src/loop/archive.rs:1409`).
This is not part of navigator lookup.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 1abae51752ae untracked 8d2db03267eb
