# Audit: B196, round 02 (lead)

## Verdict

changes needed

## Code state

matches the handoff (HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff 10a278688c19 untracked e69de29bb2d1)

## Findings

### lead-1 (P1) Pi error detection misses logs with a large `agent_end` line

- Kind: normal use
- Where: `src/loop/usage.rs:630` (`read_tail`), `src/loop/usage.rs:642` (`drop_partial_head`), `src/loop/usage.rs:605` (`usage_limit_bytes`), `src/loop/usage.rs:660` (`pi_role_failed_bytes`).
- Problem: In `pi --mode json`, the `agent_end` event has the full `messages` array of the run. A real pi 1.10.0 probe with a one-word prompt wrote a 7,997-byte `agent_end` line; in a role session with tool calls and file reads the line grows past 64 KB. `read_tail` reads only the last 64 KB of the log, and `usage_limit_bytes` / `pi_role_failed_bytes` drop the first partial line. When the 64 KB boundary falls inside the `agent_end` line, all earlier events (`message_end`, `turn_end`, `auto_retry_end`) are lost and only `agent_settled` remains. Both `usage_limit` and `pi_role_failed` then return false. A pi 429 exits 0 and the engine prints `not done` and stops with `failed` instead of `usage limit` and the next role entry. A pi 401/529 exits 0, keeps exit code 0, and the engine starts no retry and stops with `failed`. The tests use `agent_end` with `"messages":[]`, so they do not cover this.
- Reproduce: Use the worktree `blt-loop` and `blt` binaries in a scratch project with a fake `pi` on PATH. The fake writes the real pi JSON sequence: `message_end` with assistant `stopReason:"error"` and `errorMessage` `429:...` (or `401:...`), `turn_end` with the same error, `agent_end` with `"messages":[{"role":"user","content":"<70000 chars>"}]`, `agent_settled` with `"aborted":false`, exit 0. Run `blt-loop work B1` after the preparation note. With the small `agent_end` the 429 case prints `Step: dev B1, agent pi, round 01, usage limit` and stops `no agent left`; the 401 case prints `retry after exit code 1`, starts dev twice and stops `failed`. With the 70,000-byte `agent_end` the 429 case prints `not done` and stops `failed`; the 401 case prints `not done`, has exit code 0, and never prints `retry after exit code 1`.
- Expected: Both detectors find the final assistant error event even when a later `agent_end` line is larger than 64 KB. A pi 429 prints `usage limit` and takes the next role entry (or waits / `no agent left`). A pi 401/529 sets exit code 1, the engine retries once, and then stops with `failed`. Tests cover pi logs whose `agent_end` line is larger than 64 KB.

### lead-2 (P3) Report misses pi's project `sessionDir` setting

- Kind: normal use
- Where: `src/loop/report/transcript.rs:69` (`pi_session_dir`), `loop/README.md:405`.
- Problem: pi 1.10.0 reads `sessionDir` from `<agent dir>/settings.json` and from the project `<root>/.pi/settings.json`; the project setting overrides the agent setting, and pi reads it before project trust (pi `docs/configuration.md`). `pi_session_dir` reads only `<agent dir>/settings.json`. With `sessionDir` set only in `<root>/.pi/settings.json`, pi writes session files under that directory, but `blt-loop report` reads `<agent dir>/sessions` and shows `n/a` for the supervisor row. `loop/README.md` says pi uses the `<agent dir>/settings.json` setting, which omits the project setting.
- Reproduce: In a scratch project set `PI_CODING_AGENT_DIR` to an agent dir with no `sessionDir`, write `.pi/settings.json` with `{"sessionDir":"project-sessions"}`, and put a valid pi session file for the supervisor session id under `project-sessions/`. Run `blt-loop report B1` without `PI_CODING_AGENT_SESSION_DIR`. The supervisor row shows `n/a n/a - n/a n/a n/a n/a`. Real pi 1.10.0 with the same files writes its session file to `project-sessions/`, which the probe confirmed. Moving the same setting to the agent `settings.json` makes the report show the tokens (`3 4 5 6`, model and effort), as the new test asserts.
- Expected: When `PI_CODING_AGENT_SESSION_DIR` is unset, `blt-loop report` finds the supervisor session through `sessionDir` in `<root>/.pi/settings.json` too, with the project setting overriding `<agent dir>/settings.json` as pi does, or `loop/README.md` says only the environment variable, agent settings and default path are read. If project settings are supported, a test covers a relative `sessionDir` set only in `.pi/settings.json`.

## Verified claims

- Reports used: `handoff.md` only. The header says no other auditor reports; `blt-loop status B196` showed only the lead report in progress (mine). No other reports.
- Previous decision (round 01):
  - D1: pi 429 JSON error classification and next role entry. Code at `src/loop/usage.rs:348`, `:365`, tests at `src/loop/usage.rs:748` and `tests/cli.rs:14326`. `cargo test --locked --quiet --test cli loop_cruise_uses_the_next_agent_after_a_pi_usage_limit -- --exact` passed. Real `pi` 1.10.0 probe with a local mock OpenAI-compatible provider: a 429 log had `message_end`/`turn_end` assistant `stopReason:"error"` with `errorMessage:"429: {...}"`, then `agent_end`, `agent_settled`, and exit 0. Nominal detection works for a small log; lead-1 shows the remaining failure with a large `agent_end`.
  - D2: pi 401/529 non-limit errors fail the run and retry once. Code at `src/loop/usage.rs:677`, `src/loop/session/worker.rs:113`, tests `src/loop/usage.rs:822` and `tests/cli.rs:18362`. Unit test `pi_role_failed_flags_only_non_limit_assistant_errors` passed; `cargo test --locked --quiet --test cli loop_sessions_run_pi -- --exact` passed (401 gives `01-dev: ended, exit code 1`; 529 gives `retry after exit code 1`, two `started` lines, `not done`, `Stop: ... failed`, two pi calls). Real pi 1.10.0 probes (401/529, retry disabled and retry enabled with `maxRetries:1`, `baseDelayMs:50`) produced the expected `message_end`/`turn_end` and `auto_retry_end` events with exit 0. Nominal detection works for a small log; lead-1 shows the remaining failure with a large `agent_end`.
  - D3: report reads pi `sessionDir` from agent settings. Code at `src/loop/report/transcript.rs:69`, `src/loop/report.rs:919`; test `tests/cli.rs:36178`. `cargo test --locked --quiet --test cli loop_report_reads_pi_supervisor_tokens_from_session_dir_setting -- --exact` passed and shows supervisor tokens `3 4 5 6` from relative `pi-sessions`. Real pi 1.10.0 probe wrote `root/pi-sessions/<timestamp>_<sid>.jsonl` when agent settings had `"sessionDir":"pi-sessions"` and cwd was root, so relative resolution against the issue root matches pi. The project `.pi/settings.json` gap is lead-2.
- Handoff checks:
  - Round 02 changed code read in the diff: `src/loop/usage.rs`, `src/loop/session/worker.rs`, `src/loop/report/transcript.rs`, `src/loop/report.rs`, `loop/README.md`, `tests/cli.rs`.
  - `loop_sessions_run_pi`, `loop_cruise_uses_the_next_agent_after_a_pi_usage_limit`, `loop_report_reads_pi_supervisor_tokens_from_session_dir_setting`, `pi_role_failed_flags_only_non_limit_assistant_errors`, `usage_limit_matches_real_agent_limit_messages` and `pi_tokens_read_message_end_and_session_messages` passed.
  - Gates: `cargo fmt --all -- --check` exit 0; `cargo clippy --quiet --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14, 73, 795 passed with 1 ignored, and 23 passed); `git diff --check` exit 0.
  - Contract notes: none in the round 02 handoff and none in round 01; no Contract notes IDs to check.
- Mutants in a temp copy (each changed only product code and ran only the tests for that point; all caught):
  - M1 (D1) `usage.rs`: removed the `auto_retry_end` failure classification from `pi_final_event_kind`; `usage_limit_matches_real_agent_limit_messages` failed (exit 101). The cruise test still passed because its fake pi log has no `auto_retry_end`.
  - M2 (D2) `worker.rs`: removed the pi failed-run exit code assignment; `loop_sessions_run_pi` failed with `01-dev: ended, exit code 0`.
  - M3 (D3) `transcript.rs`: ignored `sessionDir` in agent `settings.json`; `loop_report_reads_pi_supervisor_tokens_from_session_dir_setting` failed, supervisor cells were `n/a`.
  - Points without mutants and why: README and other documents are text. The three contract points D1, D2 and D3 each have one mutant. The new lead-2 project settings point was checked by probe; no mutant is needed for a probe point.
- Probes:
  - Real `pi` 1.10.0 with a local 127.0.0.1 mock provider: 429, 401 and 529 errors as OpenAI-compatible and Anthropic-compatible endpoints, with pi retry off and on. Verified the JSON event shapes and exit 0.
  - Real `pi` 1.10.0 sessionDir: relative `pi-sessions` in `<agent>/settings.json` wrote under root; `project-sessions` in `<root>/.pi/settings.json` wrote under root too.
  - Large `agent_end`: fake pi with the real log shape, 70,000-byte `messages` content, through `blt-loop work` in a scratch project. 429 becomes `not done`/`failed` instead of `usage limit`; 401 has exit code 0 and no retry. The small `agent_end` cases work.
  - Report project settings: scratch project with `.pi/settings.json` `{"sessionDir":"project-sessions"}` and a supervisor session file there. `blt-loop report B1` shows supervisor `n/a`.

## Not verified

- Windows `~\` and `~` expansion in `pi_path` and PowerShell report behavior: only Linux is available here. Confirm with the Windows/PowerShell tests on Windows.
- A pi supervisor started with the pi CLI flag `--session-dir <dir>`: `blt-loop report` has no setting or env var for that directory and would show `n/a`; from round 01 this remains unverified (the flag does not set the env var). To confirm, start pi with `--session-dir DIR`, run `blt-loop work`, then `blt-loop report`.
- Default pi retry schedule (3 retries, 2/4/8 s): I ran pi with `maxRetries:1` and `baseDelayMs:50`; the final event sequence matched the retry-exhausted shape. The 14 s default delay was not waited.
