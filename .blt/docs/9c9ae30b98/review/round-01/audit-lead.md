# Audit: B196, round 01 (lead)

## Verdict

changes needed

## Code state

matches the handoff (HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff 068a3a0029ce untracked e69de29bb2d1)

## Findings

### lead-1 (P1) Pi usage limits are not detected by the loop engine

- Kind: normal use
- Where: `src/loop/usage.rs:347` (`classify_json_event`), used at `src/loop/engine/driver.rs:808`; pi runs at `src/loop/session/process.rs:241`.
- Problem: pi 1.10.0 runs with `--mode json`. On a usage limit, pi writes a JSON `message_end` and `turn_end` with `message.stopReason: "error"` and `message.errorMessage` such as `429: {"message":"You've hit your 5-hour limit ...","type":"rate_limit_error",...}`. It exits with code 0 and writes no error text to stderr. `classify_json_event` only treats top-level `type` values `error`, `turn.failed` and failed `result` as errors. It treats the pi lines as `Normal`, so `usage_limit` returns false. The engine then prints `not done` and stops with `failed` instead of printing `usage limit` and taking the next role entry (or waiting / `no agent left`), as `loop/README.md:125` and `loop/README.md:753` say.
- Reproduce: In a temp project, use a local HTTP server at `127.0.0.1` that returns HTTP 429 with the `rate_limit_error` JSON above as a mock OpenAI-compatible provider. Set a profile with `dev` as `{"agent":"pi","model":"mock/m1","effort":"high"}`, put real `pi` 1.10.0 on PATH, set `PI_OFFLINE=1` and the pi agent and session dirs, and run `blt-loop work B1` with a preparation note that skips the other preparation roles. The engine events show `Step: dev B1, agent pi, round 01, started` and `Step: dev B1, agent pi, round 01, not done`, and the stop kind is `failed`. The pi log ends with `message_end` with the assistant error, `turn_end`, `agent_end` and `agent_settled`; pi exits 0.
- Expected: The engine records `Step: dev B1, agent pi, round 01, usage limit`, marks the entry used, and starts the next entry of the role list, or prints the wait / `no agent left` result when none is free. A test covers a pi JSON usage-limit log.

### lead-2 (P1) Pi assistant errors are not treated as failed role exits

- Kind: normal use
- Where: `src/loop/session/worker.rs:185` (writes the process exit code), `src/loop/engine/driver.rs:849` (retry only when the exit code is not 0), `src/loop/session/process.rs:241` (pi JSON mode).
- Problem: pi `--mode json` exits 0 when the model request fails with an assistant error. I verified this with HTTP 429, 401 and 529 responses: the assistant message has `stopReason: "error"` and `errorMessage`, and pi exits 0. The engine only retries a role after a non-zero exit code, so a pi role with a non-usage provider error stops at once with `not done` and `failed`, with no retry. The failed-run part of `loop_sessions_run_pi` uses a fake pi that writes to stderr and exits 1, so it does not cover real pi. This is the same area as lead-1 but a different contract result: one retry, then `failed`.
- Reproduce: In a temp project, use the same setup as lead-1 with the local mock provider returning HTTP 401 `{"error":{"message":"invalid api key","type":"authentication_error"}}` or HTTP 529 overloaded, and disable pi retries in the scratch `settings.json`. Run `blt-loop work B1` with a pi-only dev profile. The events show `started`, `not done`, then stop kind `failed`, with no `retry after exit code` line and no second attempt. The pi log has the assistant error and `agent_settled`.
- Expected: A pi assistant error that is not a usage limit counts as a failed role run: the engine starts the role once more that round, then stops with `failed` if it fails again. `loop_sessions_run_pi` covers the failure with pi's real JSON error output and exit 0.

### lead-3 (P3) Supervisor pi tokens miss the sessionDir setting

- Kind: normal use
- Where: `src/loop/report/transcript.rs:107` (`files`).
- Problem: Supervisor token lookup reads only `PI_CODING_AGENT_SESSION_DIR`, else `<PI_CODING_AGENT_DIR or ~/.pi/agent>/sessions`. pi also supports `sessionDir` in `<agent dir>/settings.json`. With that setting, the supervisor row shows `n/a` for model, effort and tokens even though pi wrote the session file with the message entries. Role session rows still work from the log.
- Reproduce: In a temp project, set `PI_CODING_AGENT_DIR` to an agent dir with `settings.json` containing `"sessionDir": "<dir>"`, put a valid pi session file `<timestamp>_<sid>.jsonl` with assistant usage `3 4 5 6` in that session dir (directly or under one cwd dir), write the supervisor row with `session` equal to `<sid>`, and run `blt-loop report B1` without `PI_CODING_AGENT_SESSION_DIR`. The supervisor row shows `n/a n/a n/a n/a n/a`; the same file read through `PI_CODING_AGENT_SESSION_DIR` or the default `~/.pi/agent/sessions` shows `3 4 5 6` and its model and effort.
- Expected: `blt-loop report` also finds the supervisor session file through pi's `sessionDir` setting, relative paths resolved as pi does, or the README says that only the environment variables and the default path are read.

## Verified claims

- Reports used: handoff.md only. No other auditor report exists (the header says "no other auditor reports"; `blt-loop status B196` showed only the lead report in progress).
- Handoff claims checked:
  - Config validation (`pi` agent, `sessions`, `supervisor.default`): `cargo test --locked --quiet --bin blt-loop pi_is_a_known_profile_agent` passed; `pi_skill_file_checks_own_and_agents_fallback` passed. Mutant M8 caught.
  - Session start, prompt, resume and supervisor row: `cargo test --locked --quiet --test cli loop_sessions_run_pi -- --exact` passed. A real `pi` 1.10.0 probe with a local 127.0.0.1 mock provider expanded `/skill:blt-loop` into the user message, accepted `--mode json --session-id ... --model mock/m1 --thinking high`, wrote `<timestamp>_<sid>.jsonl` directly under the custom session dir, and the session file had `message` assistant entries with `model`, `thinkingLevel` and `usage` `input`, `output`, `cacheRead`, `cacheWrite`. Resume with `--mode json --session <sid>` appended to the same session file. Mutants M1 and M7 caught.
  - `session probe pi`: `loop_probe_runs_pi` passed; `blt-loop session probe pi mock/m1 high` with real pi against the local mock provider exited 0 and printed `probe pi, mock/m1, high: ok`. Mutant M4 caught.
  - Skill path: `loop_work_without_a_loop_file_in_pi_and_its_skill_check` passed. Real pi loaded the skill from the agent dir and from the `~/.agents/skills` fallback. Probe of missing skill: `work` refused and named the expected `.../skills/blt-loop/SKILL.md`. Probe of empty `SKILL.md`: `work` accepted it as present, the same file-existence check used for the other agents. Probe of custom `PI_CODING_AGENT_DIR`: refused with the custom path when missing. Mutants M2 and M6 caught.
  - Token report: `pi_tokens_read_message_end_and_session_messages` passed; `loop_sessions_run_pi` report row matched `20 16 14 4`. Probe with a real-format supervisor session file showed `dev` `10 8 7 2` and supervisor `3 4 5 6` with `sup-model` and `low`, including a long session path with spaces after renaming the cwd subdir; default `~/.pi/agent/sessions` path also worked. Missing, empty and unreadable role log and supervisor file showed `n/a` and no crash; a header-only session file showed `0 0 0 0`. Mutant M3 caught.
  - Installer: `loop_install_places_the_pi_skill_when_needed` passed; existing install, alias, uninstall and PowerShell tests passed. Probes checked: `--agents=claude,pi` install with alias `bl`; repeat install gives the same tree hash; alias change removes the old alias; uninstall for pi keeps the claude skill; a `~/.agents` copy suppresses the pi copy; a late failure (read-only alias dir at the pi root) rolled back all earlier roots (tree hash unchanged). Mutant M5 caught.
  - README and loop documents: the diff adds pi to `README.md`, `loop/README.md`, `loop/SKILL.md` and `loop/roles/config.md`; the config and flow prompt snapshots are updated; `cargo test --locked --quiet --test loop_prompts` passed 23 tests.
  - Gates from the README: `cargo fmt --all -- --check` exit 0; `cargo clippy --quiet --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (first run had one failure `loop_engine_session_limit_started_issue_waiting_frees_place`, a fake-claude timing test unrelated to pi; it passed alone and in the next full run); `cargo +1.89 test --locked --quiet` exit 0; `git diff --check` exit 0.
- Mutants in a temp copy (each changed only the product code and ran only the tests for that point; all caught):
  - M1 `process.rs`: `--thinking` changed to `--think`; `loop_sessions_run_pi` failed.
  - M2 `config.rs`: ignored `PI_CODING_AGENT_DIR`; `loop_work_without_a_loop_file_in_pi_and_its_skill_check` failed.
  - M3 `transcript.rs`: `cacheRead` changed to `cache_read`; `pi_tokens_read_message_end_and_session_messages` and `loop_sessions_run_pi` failed.
  - M4 `session.rs`: probe no longer gave pi a generated session id; `loop_probe_runs_pi` failed.
  - M5 `skill.rs`: installer shared fallback forced false; `loop_install_places_the_pi_skill_when_needed` failed.
  - M6 `session.rs`: removed `AI_AGENT=pi` own-agent branch; `loop_work_without_a_loop_file_in_pi_and_its_skill_check` failed.
  - M7 `work.rs`: supervisor session id read a wrong environment variable; `loop_sessions_run_pi` failed.
  - M8 `config.rs`: removed `pi` from the profile agent allowlist (configuration point, no mutant required); `pi_is_a_known_profile_agent` failed.
  - Points without mutants and why: README, SKILL, config role text and prompt snapshots are text/documents; the done-when gate items are commands, not product behavior; tests cover the new agent.
- First-round probe cases:
  - files: missing, unreadable, not made by the tool, empty: checked by probes. Missing pi skill refused with the expected path; empty skill file accepted by the existing `is_file` check (same as the other agents). Missing, empty and unreadable pi role log and supervisor session file gave `n/a` without a crash; header-only session file gave `0 0 0 0`; a file named for another session id is ignored. Installer source SKILL.md missing, empty and unreadable is covered by the passing `loop_install_alias_install_failures_keep_old_files` test.
  - a tool or command failing in the middle of a change: all or nothing: checked by probe. The installer failed on a read-only alias directory at the pi root after committing earlier roots; the whole home tree hash was unchanged. The existing alias-failure test also passed.
  - parallel work: other loops, other issues changing main: not used here, because this change adds no registry lock, git merge or shared main state changes. A probe of `blt-loop config --show` with `sessions: {"pi": 1}` showed the key with no problems.
  - repository: submodules, nested checkouts, renames, long histories: not used here for submodules, nested checkouts and long histories, because no git command or repository traversal is added or changed. Renaming the pi session cwd subdirectory was checked by probe and the report still found the session file.
  - system: another OS, another git version, long paths, a file system that ignores letter case: long paths with spaces checked by probe (supervisor session file found); another OS not used here, because only Linux is available, and the existing PowerShell installer tests ran with `pwsh` in the full suite and passed; another git version not used here, because no git call changed; a case-insensitive file system not used here, because only Linux is available.
  - a run started again or stopped in the middle: checked by probes. Re-running the pi installer gave the same tree hash; stopping a pi role session with `blt-loop session stop` gave `01-dev: ended, stopped by blt-loop session stop`, and `report` worked afterwards. Restarting a failed pi role in the engine is the subject of lead-2.

## Not verified

- A pi supervisor started with the CLI flag `--session-dir <dir>`: the pi source (`main.js`, `cli/args.js`) shows that flag does not set `PI_CODING_AGENT_SESSION_DIR` for child processes, so the report would miss the supervisor session file as in lead-3. To confirm, start a pi supervisor with `--session-dir`, run `blt-loop work`, and run `blt-loop report`.
- A Codex or Claude role started by a pi supervisor inherits `AI_AGENT=pi`; `own_agent` would return `pi` inside such a role. I did not find a loop command that a role session runs which uses `own_agent`. To confirm, run one of those role sessions from a pi supervisor and run `blt-loop receive` or `blt-loop navigate save` inside it.
