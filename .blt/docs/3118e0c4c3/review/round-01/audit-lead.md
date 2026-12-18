# Audit: B192, round 01 (lead)

## Verdict

changes needed (one P2, one P3)

## Code state

`Code:` matches the handoff (HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff 5c9474e7817f untracked e69de29bb2d1). Worktree `/config/workspace/Billet-b192`; `git status --short` shows only the 8 files of the handoff. No other auditor reports; the sources are `handoff.md` and this audit. Worktree unchanged by the audit.

## Findings

### lead-1 (P2) No behavior test for a session limit above 1

- Kind: normal use
- Where: `tests/cli.rs:56984-57484`; `src/loop/session_state.rs:99` (`agent_has_room`)
- Problem: Every behavior test of the `sessions` key uses a limit of 1 (`{"claude": 1}`). The only test with a larger value (`{"claude": 1, "codex": 2}`, `tests/cli.rs:57420`) checks `config --show` and problems only; it starts no session. A mutant that treats every configured limit as 1 (`active_agent_sessions(state, agent) < max.min(1)`) passes all 8 `loop_engine_session_limit_*` tests. No other test in the suite sets the key (`grep '"sessions"' tests/cli.rs`). Thus a change that breaks the configured limit value ("the most sessions", contract Change point 1) is not caught.
- Reproduce: in a copy of the worktree, change `src/loop/session_state.rs:99` to `Some(max) => active_agent_sessions(state, agent) < max.min(1),`; `cargo test --locked --test cli loop_engine_session_limit_` → all 8 tests pass. Probe on the real code (`sessions: {"claude": 2}`, three issues at `--parallel 3`, dev `claude` shim sleeping 2 s): the first two issues start `dev` with `claude` at the same time, the third prints `Step: dev … waits for agent claude`, then starts and all close. With the mutant the second issue would wait.
- Expected: a test with a limit above 1 (for example `{"claude": 2}`, three issues, `--parallel 3`; two sessions of that agent run at the same time, the third waits and starts after one ends) that fails with the `max.min(1)` mutant.

### lead-2 (P3) A running session with missing or unreadable `info`/`pid` is not counted

- Kind: forced failure
- Where: `src/loop/session_state.rs:57-101` (`session_active`, `active_agent_sessions`, `agent_has_room`)
- Problem: A running session stops counting when its `info` file cannot be read (the `agent` value is `None`, `:88`) or when its `pid` file is missing or unreadable (`session_active` returns false, `:61-63`; `session_running` in the same file returns true when `pid` is missing, `:146-149`). The count then falls below the real number of running sessions of the agent, so a run with `sessions: {"claude": 1}` starts a second `claude` session at the same time.
- Reproduce: probe (`sessions: {"claude": 1}`, issues A and B, `--parallel 2`, `CRUISE_SLEEP=dev:15`): A starts dev `claude`; B prints `waits for agent claude`. (a) `chmod 000` on A's session `info`, or (b) delete A's session `pid`: the next `blt-loop navigate cruise` starts B's dev `claude` while A's session still runs. With (b) the `Issues:` table shows both A and B as `running (claude)`.
- Expected: a running session whose `info`/`pid` cannot be read or is missing does not reduce the count below the real sessions; the start waits or fails with an error until the state is readable.

## Verified claims

- Gates (run by me in `/config/workspace/Billet-b192`): `cargo fmt --all -- --check` pass; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` pass (14, 0, 63, 746 passed with 1 ignored, 23, 0, 0 passed; 0 failed).
- Diff read with `git diff` against HEAD: `loop/README.md`, `src/loop/config.rs`, `src/loop/cruise.rs`, `src/loop/engine.rs`, `src/loop/engine/driver.rs`, `src/loop/session.rs`, `src/loop/session_state.rs`, `tests/cli.rs`. Handoff `Changes` line numbers match the files.
- Handoff tests: `loop_engine_session_limit_waits_then_starts` (`tests/cli.rs:56984`), `..._takes_next_agent` (`:57054`), `..._waiting_takes_no_parallel_place` (`:57112`), `..._work_waits_then_starts` (`:57185`), `..._started_issue_waiting_frees_place` (`:57272`), `..._counts_manual_session_start` (`:57332`), `..._applies_to_an_added_cruise_issue` (`:57378`), `..._config_show_and_problems` (`:57420`): assertion lines read; all pass (full suite above). `loop_shows_people_only_the_usage_forms` passes; it checks usage forms, not README text. I read `loop/README.md:85-106` (Supervisor) and `:695-706` (Navigator): both describe the key, in Basic English; text and configuration point, no mutant.
- Contract point "default: no limit": existing `loop_engine_parallel_profile_key_and_config_show` (`tests/cli.rs:56920`, no `sessions` key, `parallel: 2`) runs two `claude` dev sessions at the same time; probe with `sessions: {}` shows `Profile one (default), rounds: 3, sessions: none` and both run. Mutant: insert `claude: 1` when the `sessions` text is empty or `{}` fails `loop_engine_parallel_profile_key_and_config_show`. Caught.
- Contract point "next free agent of the role list": `loop_engine_session_limit_takes_next_agent` passes. Mutant: pick loop limited to `take(1)` fails this test. Caught.
- Contract point "waits with one `Step:` line": `waits_then_starts` and `work_waits_then_starts` assert the exact wait line and count 1. Mutant: remove the wait-line dedup guard (`if true`) fails `waits_then_starts`. Caught.
- Contract point "does not take one of the N places": `started_issue_waiting_frees_place` passes (`waiting_takes_no_parallel_place` also passes). Mutant: remove the `issue_waiting_agent` check from `issue_active_place` fails `started_issue_waiting_frees_place`. Caught.
- Contract point "counts sessions of `work` runs, cruise runs and manual `session start`": mutants: ignore limits in `Mode::Work` fails `work_waits_then_starts`; ignore limits in `Mode::Cruise` fails `waits_then_starts`; skip sessions without an `entry` info field (manual starts) in `active_agent_sessions` fails `waiting_takes_no_parallel_place`; ignore limits in `session_start` fails `counts_manual_session_start`. All caught.
- Contract point "project-wide and active sessions only": mutant count only the same issue fails `waits_then_starts`; mutant treat sessions with an `exit` file as active fails `waits_then_starts`. Both caught.
- Contract point "configured limit value above 1": mutant `max.min(1)` not caught → lead-1.
- Handoff claims beyond the contract: manual start and resumed question answer limits checked by probes: `session answer` is refused with the limit message while another `claude` session runs and resumes after its stop; `session one` with limit 1 chooses the next free agent (`codex`) and refuses a role whose only agent is busy. Implementation choices, not contract points; no mutant.
- `Contract notes`: the handoff has none and `blt show B192` has no `Contract notes:` section; no missing-ID finding.
- First-round cases:
  - files missing, unreadable, empty, not made by the tool: checked by probes: missing `sessions` key and `sessions: {}` use the no-limit default; a corrupt `sessions=not json` line in a run file gives an empty limit set and no crash; unreadable `info` and missing `pid` of a running session break the limit (lead-2). A directory without `info` in a `sessions` folder is skipped by `active_agent_sessions` (`session_state.rs:85`), read in code, not probed.
  - a tool or command failing in the middle of a change: all or nothing: checked by a probe: SIGKILL of the cruise driver while one issue ran and the other waited left the state readable; `navigate cruise` started a new driver and both issues closed. New writes of the wait marker and settings use a temp file and rename (`src/loop/engine.rs:176-201`, `:1014-1028`; `src/loop/session_state.rs:171-183`), read in code.
  - parallel work (other loops, other issues changing main): checked by probes: two `work` runs on two issues wait/start; cruise shares the count with a legacy `work` run's manual `session start`; stopping one issue does not stop the other. New state and `agents.lock` live under `XDG_STATE_HOME/blt-loop/` (`session_state.rs:44-52`, `:103-120`), outside the repository, so changes on `main` do not touch them.
  - repository (submodules, nested checkouts, renames, long histories): not used here, because the change adds no git calls and only reads and writes state folders under `XDG_STATE_HOME`; project key uses the existing `root_hash`.
  - system (another OS, another git version, long paths, case-insensitive file system): not used here, because only Linux was available and no other git version is involved; the new code has no git calls, uses `File::lock`, fixed ASCII names (`agents.lock`, `info`, `pid`, `exit`) and numeric session folder names (`NN`); Windows and case-insensitive file systems were not run.
  - a run started again or stopped in the middle: checked by probes: `navigate cruise stop` then a new cruise on the waiting issue closes it; a killed cruise driver restarts with `navigate cruise` and both issues close; `work_waits_then_starts` closes the first issue while the second waits and later starts.
- Mutants made in a copy of the repository outside the worktree (tmp), each run only for its point: default no limit; next free agent; one wait line; no cruise place while waiting; work count; cruise count; manual session start counted; manual session start refuses; project-wide count; active sessions only; configured limit > 1 (not caught, lead-1). Points without mutants: `config --show` text/validation and `loop/README.md` (text/configuration); `session one` and resumed answer (not contract points, checked by probes); gates (commands above).

## Not verified

- Start race between a run without `sessions` and a limited run: a run with no limit does not take `agents.lock` during launch (`src/loop/engine/driver.rs:1437-1458`, `src/loop/session.rs:1194-1220`), and `launch_session` writes `info` before the worker writes `pid` (`src/loop/session.rs:964-985`). If a limited run counts in that window, `session_active` sees no `pid` and counts no session, so it could start one session above the limit. Not reproduced: the window is small; a probe with a delay between the `info` and `pid` writes (or a concurrent start from an unlimited run) would confirm it.
- Windows behavior of `std::fs::File::lock` and `pid_running` was not run.
