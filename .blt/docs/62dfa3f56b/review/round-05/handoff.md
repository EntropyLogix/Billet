# Handoff: B159, round 05

## Summary

Fixed D1-D3 from round 04. No contract change. The code is not committed.

## Changes

- Keep 1.5.x rows with a move link orphan even when a new topic reuses the old name, so topic history and topic removal leave those rows and links in chapter history (`src/loop/navigate/model.rs`).
- Reserve thread IDs from old move links during `open` and whole-topic `move`, and record opened thread IDs in `.state.json` and `tests/snapshots/loop/navigate/start/expected.json` (`src/loop/navigate/model.rs`, `src/loop/navigate/edits.rs`).
- Parse continued lines, `onbranch:`, `gitdir:`, and `gitdir/i:` conditional includes, and unknown conditional includes in the Git-free local config reader; match canonical `git_dir`, reject empty `include.path`, and reject `core.worktree` in linked `config.worktree` (`src/loop/issue.rs`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract 1 | `tests/cli.rs:40915,42515,43130`: all close and reopen kinds, views and history hints, `general` fallback, notes hidden by parents, and no writes on reads or refusal. |
| Contract 2 | `tests/cli.rs:41215`: summary edits, stable numbers, search matches, literal `--replaces`, and refusal to reopen a second decision after a middle link is removed. |
| Contract 3 | `tests/cli.rs:41376,41466,41499,41721,41818,42832,42924,43432`: all remove forms, exact last line, no Git call or footer, `BLT_DIR`, and checks of both notes paths, registries and indexes. |
| Contract 4 | `tests/cli.rs:38791,41895,42595,43021`: move and rename keep note data and the current chapter. Live move links follow a rename. Old done threads can move to a topic and reopen. Refused edits keep all files. |
| Contract 5 | `tests/cli.rs:42045,43091`: pause holds across calls. Allowed commands still work. Blocked writes refuse before target checks. Failed `place` keeps the path and pause. |
| Contract 6 | `tests/cli.rs:42425,42465,42556,43021,43160,43311`: removal, rename, `open` and whole-topic `move` keep number limits and reserve live and dangling moved IDs. |
| Contract 7 | `tests/cli.rs:42595,42769`: a late failure or stop restores all note bytes before commit. After commit, recovery keeps the new notes and clears the journal. |
| Contract 8 | `tests/cli.rs:42169,42335,43130,43160,43218`: 1.5.x reads do not write, stale counts are not shown, and edits keep old numbers, text, dates and move links. |
| Contract 9 | `tests/cli.rs:19739,39489` and navigator prompt snapshots: command forms, role rules and results. |
| Contract 10 | See Checks run. |
| D1 | `tests/cli.rs:43218`: plain `show` and `--history` on `general.api` omit the old moved `general.T1` row without changing files. `remove topic general.api` and `rename topic general.api web` keep `general.T1` and its link to `alpha.T1` in chapter history and leave `alpha` unchanged. |
| D2 | `tests/cli.rs:43311,43160,43021`: `open` and whole-topic `move` into `gamma` skip `gamma.T1` and use `gamma.T2`. `done general.T9` keeps pointing to `gamma.T1`, `find gamma.T1` prints `No notes match.`, and the limit holds after removal and in later calls. Round 03 rename checks still pass. |
| D3 | `tests/cli.rs:43432,42832,42924,41818`: `show` and `remove` agree on continued values, non-matching `onbranch:` and `gitdir:`, empty `include.path`, and symlinked `.git` `gitdir:` links, with no Git shim call on `remove` and unchanged branch notes, registries and indexes. Matching `onbranch:` bare config refuses like `show`, unknown `includeIf` refuses safely, and round 03 bare and local include tests pass. |

## Contract notes

None listed for this round.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check` and `git diff --check`: exit 0.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet`: exit 0, 594 passed, 1 ignored (13 + 0 + 44 + 515 + 22 + 0).
- `cargo +1.89 test --offline --locked --quiet`: exit 0, 594 passed, 1 ignored (13 + 0 + 44 + 515 + 22 + 0).
- Linux only. Windows and file systems that ignore case were not checked.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff e474f405d8c7 untracked 3ee23f83160b
