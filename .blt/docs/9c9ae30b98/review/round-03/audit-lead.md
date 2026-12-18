# Audit: B196, round 03 (lead)

## Verdict

changes needed

## Code state

Matches the handoff (HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff 6ef3b0982f2c untracked e69de29bb2d1).

## Findings

### lead-1 (P1) An empty project sessionDir hides Pi supervisor tokens

- Kind: normal use
- Where: `src/loop/report/transcript.rs:69-83`.
- Problem: Pi lets the empty project value override the agent value and uses the default session directory. Billet drops the empty project value and looks in the agent's custom directory instead.
- Reproduce: In a test checkout set `<agent dir>/settings.json` to `{"sessionDir":"agent-sessions"}`, set `.pi/settings.json` to `{"sessionDir":""}`, and unset `PI_CODING_AGENT_SESSION_DIR`. The installed Pi 1.10.0 `SettingsManager` returned `""`; its `SessionManager` wrote the local `sup` session under `<agent dir>/sessions`. With that session ID in the issue's `sessions.jsonl`, `blt-loop report` showed `n/a` for all four counts. Changing the project setting to `agent-sessions` and copying the same session there gave `3 4 5 6`.
- Expected: Find the Pi session in the default directory and show `3 4 5 6` when the project has the empty setting. A missing project key must still let the agent setting win.

### lead-2 (P1) The Pi installer rejects a supported agent directory

- Kind: normal use
- Where: `loop/install.sh:11,308`, `src/loop/skill.rs:506`, `src/loop/config.rs:785-796`.
- Problem: The installer and skill check take a leading `~/` as text, but Pi expands it to the home directory.
- Reproduce: With a fresh `HOME` and `PI_CODING_AGENT_DIR='~/other-agent'`, run `loop/install.sh --pi`. It exited 1 with `refusing to install blt-loop: cannot write new files: No such file or directory (os error 2)`. Pi 1.10.0 `getAgentDir()` returned `$HOME/other-agent`. Running the same install with `PI_CODING_AGENT_DIR="$HOME/other-agent"` worked and placed the skill there.
- Expected: Both forms install the skill in the same place. The role start check finds that skill with either form.

### lead-3 (P2) The shared skill gives Pi a missing fallback command

- Kind: normal use
- Where: `loop/SKILL.md:10-23`, `src/loop/skill.rs:793-804`, `tests/cli.rs:33071-33080`.
- Problem: Pi uses the shared skill when it is present, but that skill tells Pi to use the Pi-only path if `blt-loop` is not on `PATH`.
- Reproduce: With a fresh `HOME`, run `loop/install.sh --codex` and then `loop/install.sh --pi`. In a shell with neither install nor build binaries on `PATH`, read the `- Pi:` line in `~/.agents/skills/blt-loop/SKILL.md`. Its command, `"$HOME/.pi/agent/skills/blt-loop/bin/loop" flow`, failed with `not found`. `"$HOME/.agents/skills/blt-loop/bin/loop" flow` worked.
- Expected: With only the shared skill installed, the Pi skill gives a fallback that works without `blt-loop` on `PATH`. The fallback also works with only the Pi skill installed.

## Verified claims

- Used `audit-2.md`. It accepted the round and listed no findings. A local probe confirmed its open question about an empty project `sessionDir` (lead-1).
- Round 02 D1 and round 01 D1/D2: read `src/loop/usage.rs:345-396,631-754` and `src/loop/session/worker.rs:113-116`. Ran `pi_errors_are_found_before_a_large_agent_end_line` (`src/loop/usage.rs:806`), `loop_cruise_uses_the_next_agent_after_a_pi_usage_limit_with_a_large_agent_end` (`tests/cli.rs:14381`), and `loop_sessions_run_pi` (`tests/cli.rs:18417`). The unit test checks 429, 401, 529 and success with small and large `agent_end` lines. The cruise test checks `usage limit`, the next agent, `handoff written` and `closed`. The session test checks a 401 log over 64 KB gives exit code 1 and 529 gives one retry, two starts and a stop with `failed`. It also checks the start and answer arguments, the same session ID, and role tokens `20 16 14 4`.
- Round 02 D2 and round 01 D3: read `src/loop/report/transcript.rs:37-84` and `loop/README.md:404-409`. Ran `loop_report_reads_pi_supervisor_tokens_from_session_dir_setting` (`tests/cli.rs:36238`) and `loop_report_reads_pi_supervisor_tokens_from_project_session_dir_setting` (`tests/cli.rs:36309`). Both passed: a relative agent or project setting gives `3 4 5 6`, and a non-empty project setting wins against the agent session with input 9. The README names both files. The empty setting fails (lead-1).
- Read the diff from the branch base. `README.md:709-722` names Pi, its skill call, and session permissions. No contract note IDs to check.
- `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --locked --quiet`, and `git diff --check` passed. The full suite passed 908 tests with 1 ignored.
- Mutants in a scratch copy, each run against one test: dropping the rest of a long log line made `pi_errors_are_found_before_a_large_agent_end_line` fail on `limit large`; leaving exit code 0 unchanged made `loop_sessions_run_pi` fail on the 401 check; using the agent setting before the project setting made the project report test get 9 instead of 3. All were caught. No mutants for text or settings text. The new findings have direct probes, not new handoff tests.

## Not verified

- Pi provider errors with its own default retries: the tests give the expected JSON without network calls. A controlled provider test would check the whole retry event stream.
- Pi on Windows: native paths and process start were not checked on Windows.
- A supervisor started with `--session-dir DIR`: no check of whether `blt-loop report` can find that session. Run Pi and then the report with a custom CLI directory.
