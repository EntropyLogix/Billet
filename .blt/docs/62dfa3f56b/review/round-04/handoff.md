# Handoff: B159, round 04

## Summary

Fixed D1-D5 from round 03. No contract change. The code is not committed.

## Changes

- Check the common Git config and its local includes without running Git
  for `remove`. A linked checkout cannot make a bare common dir non-bare.
- Keep old thread IDs when a chapter is renamed or notes are removed.
  Refuse a rename that gives an old ID to different work.
- Refuse `place` when it cannot read the pause state of the active notes.
- Count threads from the notes when a chapter has a 1.5.x index.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract 1 | `tests/cli.rs:40915,42515,43130`: all close and reopen kinds, views and history hints, `general` fallback, notes hidden by parents, and no writes on reads or refusal. |
| Contract 2 | `tests/cli.rs:41215`: summary edits, stable numbers, search matches, literal `--replaces`, and refusal to reopen a second decision after a middle link is removed. |
| Contract 3 | `tests/cli.rs:41376,41466,41499,41721,41818,42832,42924`: all remove forms, exact last line, no Git call or footer, `BLT_DIR`, and checks of both notes paths, registries and indexes. |
| Contract 4 | `tests/cli.rs:38791,41895,42595,43021`: move and rename keep note data and the current chapter. Live move links follow a rename. Old done threads can move to a topic and reopen. Refused edits keep all files. |
| Contract 5 | `tests/cli.rs:42045,43091`: pause holds across calls. Allowed commands still work. Blocked writes refuse before target checks. Failed `place` keeps the path and pause. |
| Contract 6 | `tests/cli.rs:42425,42465,42556,43021,43160`: removal and rename keep number limits. A rename cannot reuse an old ID for other work. A link to an absent old note keeps its ID out of new work. |
| Contract 7 | `tests/cli.rs:42595,42769`: a late failure or stop restores all note bytes before commit. After commit, recovery keeps the new notes and clears the journal. |
| Contract 8 | `tests/cli.rs:42169,42335,43130,43160`: 1.5.x reads do not write, stale counts are not shown, and edits keep old numbers, text, dates and move links. |
| Contract 9 | `tests/cli.rs:19739,39489` and navigator prompt snapshots: command forms, role rules and results. |
| Contract 10 | See Checks run. |
| D1 | `tests/cli.rs:41818,42832`: a real bare clone and the earlier bare cases refuse with empty stdout and no Git shim calls. Both notes paths, both registries and both indexes stay as they were. |
| D2 | `tests/cli.rs:43021,43160`: `beta.T1` cannot take the removed `alpha.T1` ID. A refused rename changes no bytes. A fresh name or a return to the same thread's old name works. A live link follows a rename; a link to an absent note still keeps its old ID. |
| D3 | `tests/cli.rs:43091`: with unreadable `.state.json`, `place` refuses even with a bad target name. It makes no target and leaves the loop file and notes alone. Start still shows the pause after access returns. |
| D4 | `tests/cli.rs:42924`: Git and Git-free lookup use the same main notes with local includes, including paths with spaces and `#`. A later bare setting wins. `remove` changes only the main notes and makes no Git call. |
| D5 | `tests/cli.rs:38533,39292,43130`: start and `show chapter alpha` count zero open threads in a stale 1.5.x chapter. `find` shows the closed thread. Reads keep all bytes. Start still works with unreadable thread and topic files in other current-format chapters. |

## Contract notes

None listed for this round.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check` and `git diff --check`: exit 0.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet`: exit 0, 591 passed, 1 ignored.
- `cargo +1.89 test --offline --locked --quiet`: exit 0, 591 passed, 1 ignored.
- Linux only. Windows and file systems that ignore case were not checked.
  Git-free lookup does not use conditional Git includes to find a main
  checkout; it refuses if the local config cannot prove one exists.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 7e82be674d29 untracked b7a5a7c8c8a7
