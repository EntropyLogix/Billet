# Handoff: B57, round 01

## Summary

`blt-loop session start ID ROLE [--extra N]` now starts a role again when the last session of that role in that round is not running and ended with a non-zero numeric exit code. A running session always blocks. A session that ended with exit code 0 blocks as before (the contract audit, designer and architect exceptions stay). For an extra auditor, `audit-N.md` of the failed session stays and is not rendered again. Each session keeps its own line in `sessions.jsonl`. `roles/supervisor.md` says when to restart and when to ask the person; `loop/README.md` describes the rule.

## Changes

- `loop/bin/loop`: new `last_session` (the session dir of a round and role with the highest number, sorted as numbers) and `session_failed` (not running, `exit` file holds a number other than 0). `session_start`: the running check comes first; then the "already exists" refusal is skipped when the last session failed; the `audit-N.md` refusal is skipped when the last session of that extra auditor failed, and the template is rendered only when the report is missing. Refusal texts are unchanged.
- `loop/roles/supervisor.md`, "Results of wait": `ended, exit code N` with N not 0: on a short error (network, API limit, service busy) start the same role again once for that role in that round; if it fails again or the error is of another kind, ask the person. Stopped or gone sessions: ask the person.
- `loop/README.md`, `session start`: the third exception (restart after a non-zero exit code), the kept `audit-N.md`, the lines in `sessions.jsonl`, and what still blocks.
- `tests/cli.rs`: new test `loop_session_starts_a_failed_role_again`; in `loop_sessions_run_the_agents` the refusal after a failed dev session is removed, because that start is now allowed (covered by the new test).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| A failed role session starts again in the same round without manual cleanup (dev) | `tests/cli.rs:11468` `loop_session_starts_a_failed_role_again`: dev with `FAKE_ACT=fail` ends with exit code 1, then `session start ID dev` prints `Started: 01-dev ` and ends with exit code 0 |
| Same for the lead | same test: lead fails with exit code 1, then a new lead start succeeds (`Started` via `s.ok`) |
| Extra auditor: report of the failed session stays, new session works on it | same test, `tests/cli.rs:11518`-`11523`: after audit-2 fails, the report is overwritten with a marker; the restart prints `Started: 01-audit-2 ` and the report still holds the marker |
| A successful session still blocks a second start | same test, `tests/cli.rs:11494`: after the dev session ended with exit code 0, a third start is refused with `a session of dev in round 01 of B1 already exists; blt-loop does not start it again.`; for audit-2 the refusal `.../audit-2.md already exists` after exit code 0 |
| A running session still blocks, also after a failed one | same test, `tests/cli.rs:11544`: lead failed, a new lead runs (`FAKE_ACT=sleep`), a further start is refused with `a session of lead in round 01 of B1 is already running.`; existing check at `tests/cli.rs:10980` |
| `sessions.jsonl` keeps a line for each session | same test, `tests/cli.rs:11505`-`11506`: two `dev` lines, exits `"1"` then `"0"`, different session ids |
| Existing repeat rules unchanged | `loop_session_starts_the_contract_auditor` (`tests/cli.rs:11789`) and the rest of `loop_*` tests pass |
| `roles/supervisor.md` tells when to restart and when to ask | `git diff loop/roles/supervisor.md`; not verified by a test |
| `loop/README.md` updated | `git diff loop/README.md`; not verified by a test |
| Gates | see Checks run |

## Checks run

- `cargo fmt --all -- --check`: first exit 1 (formatting of the new test); after `cargo fmt --all`, exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked --lib --test cli`: exit 0; lib 11 passed, cli 179 passed.
- `cargo +1.89 test --locked`: exit 0; 11 + 179 passed.
- After formatting: `cargo test --locked --test cli loop_session`: exit 0.

## Disputed

- None. Decision taken from the contract text: only a numeric non-zero exit code counts as failed. A session ended by `session stop` (`stopped`) or one whose process is gone (`gone`) does not restart; the supervisor asks the person, as before. A session whose process died but which `session wait` has not yet seen has no `exit` file and still blocks; the supervisor sees its end with `session wait` first.

## Unrelated problems recorded

- None.

Worktree: /config/workspace/Billet-b57
Branch: b57-let-blt-loop-restart-a-role-session-that-failed
Fingerprint: HEAD 8e05848669d8c362d873d12c12799b14fb4b6880 diff 08cfe1879df0 untracked e69de29bb2d1
