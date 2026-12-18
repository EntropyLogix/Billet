# Audit: B196, round 03 (2)

## Verdict

accepted

## Code state

matches the handoff (HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff 6ef3b0982f2c untracked e69de29bb2d1)

## Findings

None.

## Verified claims

- Reports used: `handoff.md` only. The header says no other auditor reports. `blt-loop status B196` showed only the lead report in progress (mine) and no other auditor report.
- Previous decision (round 02):
  - D1: `src/loop/usage.rs:631` (`ReverseLines`), `:685` (`usage_limit`), `:735` (`pi_role_failed`). Code read: `ReverseLines` reads the log backward in 64 KB blocks and joins a long line across block boundaries. `usage_limit` skips pi `agent_end` and `agent_settled` events (`LineKind::Skip` at `:12`, `:388`) and checks at most 4 non-empty lines. `pi_role_failed` scans back to the final pi assistant event or failed `auto_retry_end` event. `src/loop/usage.rs:806` `pi_errors_are_found_before_a_large_agent_end_line` passed for small and 70,000-byte `agent_end` logs with 429, 401, 529 and done. `tests/cli.rs:14381` `loop_cruise_uses_the_next_agent_after_a_pi_usage_limit_with_a_large_agent_end` passed: the fake pi 429 with `CRUISE_PI_BIG_AGENT_END=1` prints `Step: dev ... agent pi, round 01, usage limit`, then `agent claude ... started`, `handoff written`, `closed`. `tests/cli.rs:18417` `loop_sessions_run_pi` passed: fake pi 401 with `FAKE_PI_BIG_AGENT_END=1` writes a log over 64 KB and gives `01-dev: ended, exit code 1`; fake pi 529 gives `retry after exit code 1`, two `started` steps, `not done` and `Stop: ... failed`.
  - D2: `src/loop/report/transcript.rs:69` (`pi_settings_session_dir`), `:76` (`pi_session_dir`). Code read: the order is `PI_CODING_AGENT_SESSION_DIR`, `<root>/.pi/settings.json`, `<agent dir>/settings.json`, then `<agent dir>/sessions`; `pi_path` at `:47` resolves relative paths against the issue root. `loop/README.md:407` names both settings files and the project override. `tests/cli.rs:36309` `loop_report_reads_pi_supervisor_tokens_from_project_session_dir_setting` passed: a relative `project-sessions` set only in `.pi/settings.json` gives supervisor cells `3 4 5 6`; after an agent `sessionDir` `agent-sessions` with input 9 is added, the project setting still gives `3 4 5 6`. `tests/cli.rs:36243` `loop_report_reads_pi_supervisor_tokens_from_session_dir_setting` passed.
- Handoff checks:
  - Read the diff from `main` and the changed files. Every handoff line reference matches the files: `src/loop/usage.rs:631`, `:685`, `:735`, `:806`; `src/loop/report/transcript.rs:69`, `:76`; `loop/README.md:407`; `tests/cli.rs:14381`, `:18417`, `:36309`.
  - Contract notes: `None` in the round 03 handoff. Round 01 and round 02 handoffs also say `None`. No Contract notes ID to check.
  - Gates: `cargo fmt --all -- --check` exit 0; `cargo clippy --quiet --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14, 74, 797 passed with 1 ignored, and 23 passed); `git diff --check` exit 0.
  - Read pi 1.10.0 installed source: `dist/utils/paths.js` resolves a relative `sessionDir` from the working directory; `dist/core/settings-manager.js` merges project settings over agent settings; `dist/main.js` selects `--session-dir`, then `PI_CODING_AGENT_SESSION_DIR`, then the `sessionDir` setting; `dist/core/agent-session.js` emits `agent_end` before `auto_retry_end` and `agent_settled`; `@earendil-works/pi-agent-core/dist/agent-loop.js` puts the run messages in that `agent_end` event. This matches the new code and tests.
- Mutants in a temp copy (each changed only product code and ran only the tests for that point; all caught):
  - M1 (D1) `src/loop/usage.rs`: removed `line.extend_from_slice(&self.buf)` when `ReverseLines` joins a long line across the 64 KB block boundary; `pi_errors_are_found_before_a_large_agent_end_line` failed (exit 101, `limit large` left false, right true).
  - M2 (D2) `src/loop/report/transcript.rs`: swapped the project and agent settings order in `pi_session_dir` so agent settings win; `loop_report_reads_pi_supervisor_tokens_from_project_session_dir_setting` failed (exit 101, supervisor cells `9 4 5 6` instead of `3 4 5 6`).
  - Points without mutants and why: README and configuration text need none; the test-only changes need none. D1 and D2 are the two behavior points with new or changed tests, and each has one mutant.

## Not verified

- Windows path handling (`~\` and `~` in `pi_path`, PowerShell report path): only Linux is available here. Confirm with the Windows/PowerShell tests on Windows.
- A pi session started with `--session-dir DIR`: `blt-loop report` has no setting or environment variable for that flag and would look at the environment, settings files or default path. Confirm with a real pi session started with `--session-dir DIR`, then `blt-loop report`.
- A project `.pi/settings.json` with `"sessionDir": ""` while agent settings has a non-empty `sessionDir`: pi source treats the empty value as the default path, while `pi_settings_session_dir` treats empty as absent and would use the agent setting. Confirm with real pi and `blt-loop report` with both settings files.
- Default pi retry schedule (3 retries, 2/4/8 s): the tests use the retry-exhausted event shape. Confirm with a real pi provider error and the default retry settings.
- Real pi process with 429, 401 or 529 and a large `agent_end`: not run in this round. Confirm with a real pi provider error through `blt-loop work`.
