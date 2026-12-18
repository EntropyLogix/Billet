# Handoff: B196, round 03

## Summary

Fixed round-02 decision items D1 and D2: pi error detection now reads log lines from the end in blocks and finds the final assistant error before a large `agent_end` line, and `blt-loop report` reads pi's `sessionDir` from `<root>/.pi/settings.json` too, with the project setting overriding the agent setting.

## Changes

- `src/loop/usage.rs`: `ReverseLines` reads the log backward in 64 KB blocks without dropping a line at the tail boundary; `usage_limit` checks the last 4 non-empty lines and `pi_role_failed` scans back to the final pi assistant event. Unit tests cover small and 70,000-byte `agent_end` logs.
- `src/loop/report/transcript.rs`: `pi_settings_session_dir` reads `sessionDir`; `pi_session_dir` prefers the environment variable, then `<root>/.pi/settings.json`, then `<agent dir>/settings.json`, then `<agent dir>/sessions`, with relative paths resolved against the root.
- `loop/README.md`: names both pi settings files and the project override.
- `tests/cli.rs`: fake pi agents can write a 70,000-byte `agent_end` line; new large-agent-end cruise test and project-settings report test; `loop_sessions_run_pi` uses large `agent_end` for 401 and 529.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: pi 429 with `agent_end` larger than 64 KB gives `usage limit` and the next role entry | `src/loop/usage.rs:631` (`ReverseLines`), `:685` (`usage_limit`); `src/loop/usage.rs:806` `pi_errors_are_found_before_a_large_agent_end_line` passed for small and 70,000-byte `agent_end`; `tests/cli.rs:14381` `loop_cruise_uses_the_next_agent_after_a_pi_usage_limit_with_a_large_agent_end` passed with `Step: dev ... agent pi, round 01, usage limit`, `Step: dev ... agent claude, round 01, started`, `handoff written`, `closed`. |
| D1: pi 401/529 with `agent_end` larger than 64 KB gives exit code 1, one retry and `failed` | `src/loop/usage.rs:735` (`pi_role_failed`); `src/loop/usage.rs:806` passed for `PI_401` and `PI_529` large logs; `tests/cli.rs:18417` `loop_sessions_run_pi` passed with `FAKE_PI_BIG_AGENT_END=1`: 401 log length >64 KB gives `01-dev: ended, exit code 1`; 529 gives `retry after exit code 1`, two `started` steps, `not done`, `Stop: ... failed`. |
| D2: report reads pi supervisor tokens from a relative `sessionDir` in `<root>/.pi/settings.json`, and the project setting overrides agent settings | `src/loop/report/transcript.rs:69` (`pi_settings_session_dir`), `:76` (`pi_session_dir`); `loop/README.md:407` names both settings files; `tests/cli.rs:36309` `loop_report_reads_pi_supervisor_tokens_from_project_session_dir_setting` passed: project-only relative `project-sessions` gives supervisor cells `3 4 5 6`; after adding agent setting `agent-sessions` with input 9, project still gives `3 4 5 6`. Existing `tests/cli.rs:36238` agent-settings test still passed. |
| Gates from README | `cargo fmt --all -- --check` exit 0; `cargo clippy --quiet --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14, 74, 797 passed with 1 ignored, 23 passed); `git diff --check` exit 0. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0 (14 + 74 + 797 passed, 1 ignored + 23 passed)
- `git diff --check`: exit 0

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b196
Branch: b196-try-the-pi-coding-agent-as-a-blt-loop-agent
Fingerprint: HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff 6ef3b0982f2c untracked e69de29bb2d1
