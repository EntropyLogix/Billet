# Decision: B192, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Add a test for a session limit above 1 (lead-1)

- Change: Add a behavior test with a `sessions` limit above 1 (for example `{"claude": 2}`) and three issues at `--parallel 3`: two sessions of `claude` run at the same time, the third prints the wait line and starts after one frees. The test must fail when `agent_has_room` treats every limit as 1 (`max.min(1)` mutant of lead-1).
- Where: `tests/cli.rs` (next to `loop_engine_session_limit_waits_then_starts`).
- Done when: the new test passes on the code and fails with `Some(max) => active_agent_sessions(state, agent) < max.min(1),` in `src/loop/session_state.rs`; gates pass.

### D2 (P3) Do not let missing or unreadable session state drop the limit (lead-2)

- Change: A running session whose `info` cannot be read or whose `pid` is missing or unreadable must not reduce the count below the real sessions; the start waits or fails with an error, and `session_active` and `session_running` agree on a missing `pid`.
- Where: `src/loop/session_state.rs` (`session_active`, `active_agent_sessions`, `agent_has_room`); `tests/cli.rs`.
- Done when: a test where a running limited session has its `pid` removed (and/or `info` unreadable) does not let a second session of the same agent start; it fails with the round 01 code and passes after the change.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No other auditor reports and no other point rejected. |

## Decided by the person

No contract or scope point needs a decision; the contract is not changed. The profile key name `sessions`, its range 1 to 99, and the limit checks for `session one` and resumed answers stay implementation choices as the handoff says.

## Sources

- `.blt/docs/3118e0c4c3/review/round-01/audit-lead.md` (lead audit; no other auditor reports)
- `.blt/docs/3118e0c4c3/review/round-01/handoff.md`
- lead-1: D1. lead-2: D2.
