# Decision: B196, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Find pi errors when the `agent_end` line is larger than 64 KB

- Change: Make pi usage-limit and failed-run detection find the final assistant error event in the pi log even when a later `agent_end` line is larger than the 64 KB tail window, so pi 429 still prints `usage limit` and takes the next role entry, and pi 401/529 still sets exit code 1, retries once and stops with `failed`. Add tests where the pi `agent_end` line is larger than 64 KB.
- Where: `src/loop/usage.rs:630` (`read_tail`), `:642` (`drop_partial_head`), `:605` (`usage_limit_bytes`), `:660` (`pi_role_failed_bytes`), `tests/cli.rs` pi fake agent, cruise test and `loop_sessions_run_pi`, `src/loop/usage.rs` unit tests.
- Done when: pi JSON error logs with an `agent_end` line larger than 64 KB give `Step: dev ... agent pi ..., usage limit` and the next role entry for 429, and exit code 1, one retry and `failed` for 401/529; tests cover both; all gates pass.

### D2 (P3) Read pi `sessionDir` from project settings too

- Change: When `PI_CODING_AGENT_SESSION_DIR` is unset, read pi's `sessionDir` from `<root>/.pi/settings.json` as well as `<agent dir>/settings.json`, with the project setting overriding the agent setting as pi does, and update `loop/README.md` to name both places. If project settings are not supported, state in `loop/README.md` that only the environment variable, agent settings and default path are read.
- Where: `src/loop/report/transcript.rs:69` (`pi_session_dir`), `loop/README.md:405-408`, `tests/cli.rs` supervisor report tests.
- Done when: `blt-loop report` shows supervisor pi tokens from a session file in a relative `sessionDir` set only in `<root>/.pi/settings.json`, the README names both settings files, and a test covers it (or the README states the limit if project settings are not supported).

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

Contract points changed: none. No contract text changed. The person asked for the audit; no finding was rejected.

## Sources

- `.blt/docs/9c9ae30b98/review/round-02/handoff.md`
- `.blt/docs/9c9ae30b98/review/round-01/decision.md`
- No other auditor reports.
