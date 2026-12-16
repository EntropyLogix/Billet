# Handoff: B159, round 12

## Summary

A planned write to a new `history.md` or `.state.json` does not replace
a file that appears before the write. Undo and restart keep the file.
All README checks passed, including the Rust 1.89 tests.

## Changes

- Put a new file in place with a hard link that fails if the path is
  taken. Keep the staged link until the batch ends.
- Use that link to tell which file the batch put in place. Undo removes
  only that file. Recovery still reads both old journal forms.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:41670` adds foreign bytes just before the final write in a 1.5.x chapter. It checks `history.md` on a write refusal, a forced write error and a process stop, and `.state.json` on a write refusal after the batch puts its own history in place. The calls that finish exit 2 with no success text. Recovery clears the stopped batch. The whole notes tree matches the old files plus the foreign bytes. |
| Contract 1 | `tests/cli.rs:40916,42682,43263` check close and reopen, views, hidden notes, the switch to `general`, history hints, refusals and reads that change no files. |
| Contract 2 | `tests/cli.rs:41216,41377` check topic summaries, stable numbers, search rows, no matches, literal flag text, and replacement chains under a closed parent after a middle link is removed. |
| Contract 3 | `tests/cli.rs:41420,41510,41560,41609,41670,41743,41844,41880,41977,43076` check removal of each kind, views, output, the current chapter, foreign files and Git and non-Git cases. The linked checkout test compares Git calls to `find` and checks the note stores, Git indexes and `BLT_DIR`. `src/loop/navigate.rs:1534` uses `issue::locate`. The branch diff does not change `src/loop/issue.rs` or `src/store.rs`. |
| Contract 4 | `tests/cli.rs:38791,42062,42839,43154` check move and rename, unchanged note data, the current chapter, whole-topic move links, refusals and moving and reopening an old done thread. |
| Contract 5 | `tests/cli.rs:42212,43224` check pause across calls, allowed reads and removals, the resume hint before target checks, and no changes to notes or settings on refusal. |
| Contract 6 | `tests/cli.rs:41420,42592,42632,42723,43154,43444` check that decision and thread numbers are not used again after close, remove, rename, move or reuse of a chapter name. |
| Contract 7 | `tests/cli.rs:42839,43013` check late write failure, stopped rename or removal, and keeping a removal after commit. `tests/cli.rs:39858,39962` check restart with old journal forms. `tests/cli.rs:41670` checks restart with the new form. |
| Contract 8 | `tests/cli.rs:42336,42502,43263,43293,43351` check 1.5.x reads without edits, stale indexes, old done and moved rows, and the same numbers, text and dates after edits. |
| Contract 9 | `tests/cli.rs:19739,39489` and the Navigator snapshots check usage, the role, guide and views. `loop/README.md:708-719` keeps shared lookup, no Git footer for `remove`, and the fixed last line. |
| Contract 10 | All README checks passed. See Checks run. |

## Contract notes

None listed in the role header. The earlier scope still holds:
`remove` uses shared lookup and does not read Git files. The write
check covers the file and path named in the contract, not all races.

## Checks run

- The new regression failed before the fix: the command exited 0 and
  replaced the foreign file. All four cases pass with the final code.
- `cargo fmt --all`, `cargo fmt --all -- --check` and `git diff --check`: exit 0.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet`: 598 passed, 1 ignored.
- `cargo +1.89 test --offline --locked --quiet`: exit 0, 598 passed,
  0 failed, 1 ignored. The navigator ran it at the fingerprint below
  and recorded the result on B159. The log is `tmp/night/b159-r12-rust189.log`.
- `cargo check --offline --locked --quiet --target x86_64-pc-windows-msvc`:
  exit 0. Windows was not linked or run. A file system without hard
  links will refuse a new file write without replacing a file.

## Disputed

None. The round 08 Git reader points stay set aside. The round 09
shared lookup points stay with B168.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff b542e8da4b4e untracked 5cb30ebff89b
