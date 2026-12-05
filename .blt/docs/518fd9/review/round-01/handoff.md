# Handoff: B91, round 01

## Summary

`blt-loop archive` and `archive --finish` now collect issues that are not closed. When they are the only cause, `Next:` gives the command without them and names them with status. Other causes keep the old `Next:` line.

## Changes

- `loop/bin/loop`: `archive_one` records a not-closed issue (`archive_open_ids`) and goes on, not refusing at once. After the loop, `archive_refuse_open` prints one `blt-loop: ID is STATUS: only closed issues can be archived` line per issue and the new `Next:` line. `archive_refuse` uses `archive_hint` when set. Kept IDs are the given words, minus the not-closed ones (also repeated ones).
- `tests/cli.rs`: new test `loop_archive_next_names_command_without_issues_not_closed`.
- `loop/README.md`: one paragraph on the new `Next:`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. One not closed: command without it, with status and when | `loop_archive_next_names_command_without_issues_not_closed`: `archive A X B` -> `Next: blt-loop archive A B (X is open; archive it after it is closed)` |
| 1. Some not closed | same test: `archive X A Y B` -> `... A B (X is open, Y is claimed; archive them after they are closed)`; repeated X -> one entry |
| 1. All not closed | same test: `archive Y` -> `Next: Y is claimed; archive it after it is closed`; `archive X Y` -> `Next: X is open, Y is claimed; archive them after they are closed` |
| 2. Same for `--finish` | same test, second pass of the loop, with `archive --finish` and valid summaries; state (HEAD, index, summary.md) unchanged |
| 3. Other causes keep the old `Next:` | same test, end: edited document + not closed issue -> `Next: a person fixes the cause, then runs blt-loop archive --finish X A again`; existing tests `loop_archive_refusal_names_issues_left`, `loop_archive_prints_commands_with_blt_dir` pass |
| 4. Tests cover one, some, all | the test above |
| 4. Basic English | text is short; not verified by an auditor |

## Contract notes

None.

## Checks run

- `cargo fmt --check`: clean
- `cargo clippy --all-targets -- -D warnings`: clean
- `cargo test`: 214 passed, 0 failed

## Disputed

None. Choice to check: when a not-closed issue and another cause are both in one run, the other cause wins and the old `Next:` line is printed (contract point 3: "only causes").

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b91
Branch: b91-name-the-archive-command-without-the-issues-that-are-not-closed
Fingerprint: HEAD d737c68607265551ea34715e620eb138a3b718dd diff 3a0de9524bab untracked e69de29bb2d1
