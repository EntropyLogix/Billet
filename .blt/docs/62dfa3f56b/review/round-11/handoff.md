# Handoff: B159, round 11

## Summary

`remove` keeps foreign files in both cases from round 10. A different
file at a checked note path stops removal. A new `history.md` stays as
it is. If old closed threads need that file, removal stops.

## Changes

- Keep the file handles from the note reads. Compare file IDs before
  removal. Use the same journal and undo path as before.
- Use the history state from the read to plan the write. If the file was
  absent and is needed, the batch requires a free path. Use the same
  rule for a new metadata file.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:41560` swaps a real topic file for foreign bytes during chapter removal and for a copy with the same bytes during topic removal. Both refuse without success text. All notes match the bytes and paths at resume, the moved note stays intact, and no journal stays. `src/loop/navigate/batch.rs:1266` checks the file ID just before removal. The old new-path test at `tests/cli.rs:41510` and the recovery tests still pass. |
| D2 | `tests/cli.rs:41609` adds `history.md` after the history read. Topic and thread removal without closed rows leave the foreign bytes and finish. With a 1.5.x done row that needs history, thread removal refuses with no success text, no changes to the notes at resume and no journal. `src/loop/navigate.rs:690` stages history from the read. `src/loop/navigate/batch.rs:1175` refuses a new write if the path is in use when the batch is planned. |
| Contract 1 | `tests/cli.rs:40916,42609,43190` check close and reopen for all four kinds, the views, notes hidden by a parent, the switch to `general`, history hints, refused edits and reads that change no files. |
| Contract 2 | `tests/cli.rs:41216,41377` check the topic summary, stable numbers, search rows and no matches. Replace closes the old choice, `--` keeps literal text and a closed parent does not bypass the chain check, even after a link is removed. |
| Contract 3 | `tests/cli.rs:41420,41510,41560,41609,41670,41771,41807,41904,43003` check the four remove forms, open and closed notes, output, current chapter, foreign files and Git and non-Git cases. The linked checkout test compares Git calls to `find`, checks both Git indexes and both note stores, and tests `BLT_DIR`. `src/loop/navigate.rs:1534` uses `issue::locate`. The diff from the branch base has no changes to `src/loop/issue.rs` or `src/store.rs`. |
| Contract 4 | `tests/cli.rs:38791,41989,42766,43081` check move and rename, retained note data, the current chapter, whole-topic move links, refused targets and moving and reopening an old done thread. |
| Contract 5 | `tests/cli.rs:42139,43151` check pause across calls, permitted reads and removal, the resume hint before target checks, and no changes to notes or settings on refusal. |
| Contract 6 | `tests/cli.rs:41420,42519,42559,42650,43081,43371` check that decision and thread numbers are not used again after close, remove, rename, move or reuse of a chapter name. |
| Contract 7 | `tests/cli.rs:42766,42940` check no success text and unchanged files after a late failure, recovery after stopped rename or removal, and keeping a removal after commit. |
| Contract 8 | `tests/cli.rs:42263,42429,43190,43220,43278` check 1.5.x reads with no writes, old done and moved rows, a stale index and old text, dates and numbers after edits. |
| Contract 9 | `tests/cli.rs:19739,39489` and the Navigator snapshots check usage, the role, guide and views. `loop/README.md:708-719` keeps the shared Git lookup, no footer for `remove`, and the fixed last line. |
| Contract 10 | See Checks run. |

## Contract notes

None listed in the role header. The round 09 scope still holds: no Git
file reader, and no change to `issue::locate`. The person's round 10
note limits the file checks to the read and write rules in the contract.

## Checks run

- Both new tests failed with the old code and passed with the fix.
- `cargo fmt --all`, `cargo fmt --all -- --check` and `git diff --check`: exit 0.
- `cargo test --offline --locked --quiet --test cli loop_navigator_remove_`: 9 passed.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet` and `cargo +1.89 test --offline --locked --quiet`: 597 passed and 1 ignored on each toolchain.
- `cargo check --target x86_64-pc-windows-msvc`: passed. Windows was not linked or run. Other platforms were not run.

## Disputed

None. The round 08 Git reader points stay set aside. The round 09
shared lookup points stay with B168.

## Unrelated problems recorded

No new issues. B168 holds the shared lookup points.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff b666b87ef2c7 untracked 5cb30ebff89b
