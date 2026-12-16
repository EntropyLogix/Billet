# Handoff: B159, round 10

## Summary

Chapter removal keeps files that appear after it checks the notes.
The Navigator guide gives one rule for Git and `remove`.

## Changes

- Stage only the topic paths read by the model and the checked chapter
  files. Stage `history.md` only if it was read and checked.
- Say that `remove` uses the shared lookup and does not give a
  `Not committed:` line. Keep the fixed last line in the guide.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `src/loop/navigate/edits.rs:749-759` uses the loaded topics, not a new list. `src/loop/navigate/model.rs:1063-1083` records whether history was checked. `tests/cli.rs:41510-41556` adds `foreign.md` and `history.md` while `remove` reads a known topic after the list. It checks their bytes and the exact success output. Before the fix the test failed because the chapter folder was gone. After the fix it passed. |
| D2 | `loop/README.md:679-681,708-719` no longer says `without Git`. The footer rule leaves out `remove`. The guide keeps the shared lookup, no commit check or index change, and the fixed last line. |
| Contract 1 | `tests/cli.rs:40916,42499,43080` check close and reopen for all four kinds, views, notes hidden by a closed parent, the switch to `general`, history hints, refused edits, and no writes on reads. |
| Contract 2 | `tests/cli.rs:41216,41377` check topic summaries, stable decision numbers, exact search rows and the empty result. Replace closes the old choice. `--` keeps literal text. Reopen refuses when a choice in the chain is open under a closed parent, even after a link is removed. |
| Contract 3 | `tests/cli.rs:41074,41420,41510,41560,41661,41697,41794,42893` check all removal kinds, open and closed notes, foreign files, exact output, `general`, and the switch to `general`. The tests cover Git and no Git, and a linked checkout with and without `BLT_DIR`. The linked test checks the Git calls against `find` and checks that both Git indexes and the other notes stay the same. `src/loop/navigate.rs:1503` calls `issue::locate`; `git diff HEAD -- src/loop/issue.rs src/store.rs` has no output. |
| Contract 4 | `tests/cli.rs:38791,41879,42656,42971` check move and rename, note data, the current chapter, whole-topic move links, refused targets, and moving and reopening an old done thread. |
| Contract 5 | `tests/cli.rs:42029,43041` check pause across calls, allowed reads and removal, the resume hint before target checks, and no changes to notes or settings on refusal. |
| Contract 6 | `tests/cli.rs:41420,42409,42449,42540,42971,43261` check that decision and thread numbers are not used again after close, removal, rename, move or reuse of a chapter name. |
| Contract 7 | `tests/cli.rs:42656,42830` check no success output and old files after a late failure, recovery after stopped rename and removal, and keeping new files after commit. |
| Contract 8 | `tests/cli.rs:42153,42319,43080,43110,43168` check 1.5.x reads with no writes, old done and moved rows, stale index counts, and old text, dates and numbers after edits. |
| Contract 9 | `tests/cli.rs:19739,39489` and the Navigator snapshots check usage, role, guide and views. See D2 for the changed guide text. |
| Contract 10 | See Checks run. |

## Contract notes

None listed in the role header. The person set aside round 08 D1-D5
and left shared lookup stops `lead-1` and `lead-2` to B168. Round 10
does only D1 and D2 and leaves `issue::locate` as it was.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check`, `git diff --check`: exit 0.
- `cargo test --offline --locked --quiet --test cli loop_navigator_remove_chapter_keeps_files_added_during_read -- --exact`: one pass after the fix.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet` and `cargo +1.89 test --offline --locked --quiet`: 595 passed and 1 ignored on each toolchain. The rollback and recovery tests passed.
- Checked on Linux. Other platforms were not checked.

## Disputed

None. `lead-1` and `lead-2` are out of scope by the round 09 decision.

## Unrelated problems recorded

B168 holds the shared lookup faults. No new issues recorded.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 15989d0d15bf untracked 252a86aef757
