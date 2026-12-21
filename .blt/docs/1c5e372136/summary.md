# Archive: B233

## Work

Recognized the Devin free model rate limit message (`Error: Agent error: Reached free model rate limit...`) in `src/loop/usage.rs` and parsed its reset time from `in N minutes`, `in N seconds`, and `at HH:MM UTC`. Updated `src/loop/engine/driver.rs` to store the reset timestamp on limited entries, choose the next available entry in the role list, wait for the earliest future reset when all entries are limited, and allow an entry again after its reset time. Added unit and CLI tests, confirmed normal prose about rate limits does not match, and updated `loop/README.md`, `loop/roles/config.md`, `loop/roles/navigator.md`, and prompt snapshots.

## Decisions

- Adam (2026-12-20): requested this issue so Devin rate limits stop failing runs immediately.
- Closer question (`questions/03-closer.md`): approved keeping both sides of the rebase conflict in `tests/snapshots/loop/config/forms/expected.json` (main's `supervisor.projects` text and B233's `peak_hours` text).

## Rejected points

None.

## Commits

74ec651 Recognize the Devin rate limit message as a usage limit
5e3c1c2 Close Recognize the Devin rate limit message as a usage limit

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/1c5e372136/questions/03-closer.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/1c5e372136/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/1c5e372136/review/round-01/conflict-fix.diff'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/1c5e372136/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/1c5e372136/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/1c5e372136/sessions.jsonl'
