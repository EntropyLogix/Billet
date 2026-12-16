# Handoff: B159, round 13

## Summary

The first edit of 1.5.x notes no longer needs hard links. A file that
appears before the final write stays in place. Undo and restart still
restore the old notes and keep files the batch did not put there.

## Changes

- Put new `.state.json` and `history.md` files in place with a rename
  that refuses an existing target.
- Mark the staged file before the rename. If the rename took the staged
  file, undo moves the new file back before clearing the mark. If the
  stage is still there, undo leaves the target alone. Keep recovery for
  all three old journal forms.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 12 D1 | `tests/cli.rs:41785` refuses hard links and uses fresh 1.5.x notes for each of `decide`, `pause` and `remove thread`. It checks no writes on the first read, preserved decision IDs and dates, the old done thread, the new files, and no files left by the batch. Before the fix, the new test failed on the first `decide` with exit 2 at `.state.json`. |
| Round 11 D1 | `tests/cli.rs:41670` adds a late file at either new path with hard links refused. It checks write refusal, a forced late error, restart with and without foreign bytes, and restart from the old hard-link journal. In the late `.state.json` cases, `history.md` was already in place. Each failure leaves no success text. Two reads leave the same expected tree with no journal or staged files. |
| Round 10 D1 and D2 | `tests/cli.rs:41510,41560,41609` check foreign paths, replacement files with changed or equal bytes, and late history files. `loop/README.md:708-719` states the shared lookup and fixed notice. |
| Contract 1 | `tests/cli.rs:40916,43385` check close and reopen, hidden notes, the switch to `general`, history hints, refusals, stale indexes and reads that change no files. |
| Contract 2 | `tests/cli.rs:41216,41377` check topic summaries, stable IDs, matching search rows, no matches, literal flag text, and replacement chains under a closed parent after a middle link is removed. |
| Contract 3 | `tests/cli.rs:41420,41510,41560,41609,41670,41865,41966,42002,42099,43198` check all removal forms, views, output, the current chapter, foreign files, and Git and non-Git cases. The linked checkout test checks the Git call list, note stores, Git indexes and `BLT_DIR`. `src/loop/navigate.rs:1534` uses `issue::locate`; the branch diff does not change `src/loop/issue.rs` or `src/store.rs`. |
| Contract 4 | `tests/cli.rs:38791,42184,42961,43276` check move and rename, unchanged note data, the current chapter, old whole-topic move links, refusals and moving and reopening an old done thread. |
| Contract 5 | `tests/cli.rs:42334,43346` check pause across calls, reads and removal, the resume hint before target checks, and no changes to notes or settings on refusal. |
| Contract 6 | `tests/cli.rs:41420,42714,42754,42845,43276,43566` check that decision and thread numbers are not reused after close, remove, rename, move or reuse of a chapter name. |
| Contract 7 | `tests/cli.rs:42961,43135` check a late write failure, a stopped rename or removal, and keeping a removal after commit. `tests/cli.rs:39858,39962,41670,43135` cover old and new journal forms. |
| Contract 8 | `tests/cli.rs:41785,42458,42624,43385,43415,43473` check 1.5.x reads without edits, stale indexes, old done and moved rows, and the same numbers, text and dates after edits. |
| Contract 9 | `tests/cli.rs:19739,39489` and the navigator snapshots check usage, the role, the guide and views. |
| Contract 10 | All README checks passed. See Checks run. |

## Contract notes

None listed in the role header. `remove` still uses shared lookup and
does not read Git files. Races outside the read and write rules in the
contract stay out of scope.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check` and `git diff --check`:
  exit 0.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`:
  exit 0.
- `cargo test --offline --locked --quiet` and
  `cargo +1.89 test --offline --locked --quiet`: each 599 passed,
  0 failed, 1 ignored. After the last test-only edit, the same commands
  with `--test cli loop_navigator_` each passed all 62 navigator tests.
- `cargo check --offline --locked --quiet --target x86_64-pc-windows-msvc`
  and the same check for `aarch64-pc-windows-msvc`: exit 0. Windows was
  not linked or run. The macOS and Linux musl targets were not checked
  locally.

## Disputed

None. If the system or file store cannot rename without replacing a
target, the write refuses. There is no fallback that creates the final
file before the journal can tell it apart from a foreign file.
The round 08 Git reader points stay set aside. The round 09 shared
lookup points stay with B168.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff b3547e5b4b56 untracked 5cb30ebff89b
