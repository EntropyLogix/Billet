# Handoff: B35, round 01

## Summary

`blt-crew work ID [--profile NAME] [--rounds N]` makes the person's session the supervisor of one issue. New internal forms `blt-crew session start|wait|answer|stop|probe` run each role in its own detached, non-interactive session (`claude -p` or `codex exec`) through one function `launch` in `crew/bin/crew`. The personal crew file with profiles is read and checked (every problem at once). `status` shows the agent, model and effort of each document, `dev` and `status` show the supervisor's preparation note, `config` shows and writes the crew file. New role texts `supervisor.md` and `supervised.md`; `config.md`, `dev.md`, `SKILL.md`, `crew/README.md` and `usage` changed, in short Basic English (the person asked again in this session to keep agent texts short and clear).

Two real-agent findings changed the command lines (see Disputed): `claude` needs `--` before the prompt, and `codex` refuses `-s workspace-write` together with `--approve-for-me`.

## Changes

- `crew/bin/crew`:
  - crew file: `crew_file` (XDG / `%APPDATA%` path), `CREW_FILTER` (one `jq` program, every problem as one line), `ROLES_FILTER` (the role table of the chosen profile), `agent_problems` (on PATH and skill installed, only for the chosen profile).
  - `own_agent` (D14): `CLAUDECODE=1` is `claude`, a set `CODEX_THREAD_ID` is `codex`.
  - state in `${XDG_STATE_HOME:-~/.local/state}/blt-crew/<hash of Root>/<KEY>/`: `run` (state, profile, limit, base round count), `roles` (the resolved table), `sessions/NN/` (info, pid, log, exit, answered, reported).
  - `launch` builds the command line of `claude` or `codex` for start and resume; `detach` uses `setsid`, else `perl` `setpgrp`, else refuses.
  - `session start` (status checks, round limit, second start refused, `--extra N` makes `audit-N.md` first, the dev prelude runs `blt-crew dev ID` so the worktree exists and is recorded before `--add-dir`), `session wait [--timeout S]` (default 540 s, checks every 2 s), `session answer` (answer on stdin, appended as `## Answer`, resume in the same agent and session), `session stop` (TERM then KILL to the process group; run stopped), `session probe`. A hidden form `session _run DIR start|resume` is the detached wrapper; it is not in `usage`.
  - `DOCS/sessions.jsonl`: one line per session (upsert by session id, with a lock); `DOCS/questions/NN-ROLE.md`.
  - `work`: checks, new run or attach, header (run, profile table or the one no-file line, extra auditor count, running sessions, preparation note, crew mode), then `supervisor.md`.
  - `dev` header: `Designer:`/`Architect:` show the supervisor's preparation decision when no designer or architect note exists (D15). `status`: `Preparation:` line, and `[agent, model, effort]` or `[by hand]` after each handoff, report and decision of the round list. `config`: `Crew file:` line, and the crew file under `Read:` and `Write:`. `usage`: `work` form, and an "Internal forms" block.
- `crew/roles/supervisor.md`, `crew/roles/supervised.md` (new); `crew/roles/config.md` (profiles, probe, no overwrite without yes); `crew/roles/dev.md` (no question about a supervisor decision).
- `crew/SKILL.md`: `work` form in description and argument-hint, `work` in the "never start a role" list, and the one exception.
- `crew/README.md`: `work` row in The loop, new "Supervisor" section (crew file example, rules, sessions, internal forms), Layout.
- `tests/cli.rs`: fake `claude`/`codex` script `FAKE_AGENT`, helper `Supervised`, six new tests; `crew_command` now removes `CLAUDECODE`, `CODEX_THREAD_ID`, `CLAUDE_CONFIG_DIR` and sets its own `XDG_CONFIG_HOME` (before this, tests read the real `~/.config/blt/crew.json`); old tests changed for the `[by hand]` status marks, the config header and text, and the usage forms test (internal block, several optional groups).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1 `work` starts the supervisor; SKILL exception | `crew_work_without_a_crew_file` tests/cli.rs:9547 (header, `# Role: supervisor`); `crew_shows_people_only_the_usage_forms` tests/cli.rs:11128 (`work` in the list) and SKILL.md "The one exception" |
| 2 one `launch`; claude/codex; no file = own agent with defaults; unknown agent refused | tests/cli.rs:9531 (refusal names `blt-crew config`), 9547 (claude, no `--model`/`--effort`, checked after it), 9578 (codex via `CODEX_THREAD_ID`) |
| 3 crew file, profiles, all problems at once, chosen-profile install check, `--profile` without file | tests/cli.rs:9598 (every problem kind in one refusal, incl. `supervisor` key and unknown `--profile`), 9627 (`--profile lone`, `"extra": []`, codex uninstalled only in an unchosen profile), 9636/9640 (uninstalled agent in the chosen profile), 9648 (default profile, extra auditors from two agents); `--profile` without file: the refusal before 9547 |
| 4 configurator | `crew_config_shows_the_crew_file_and_probes_agents` tests/cli.rs:10065 (no file), 10072 (no write without yes, no made-up models), 10091 (file unchanged), 10120 (rejected model: probe fails), 10129 (reply without probe text fails); `crew_config_role` tests/cli.rs:9272 |
| 5 fixed permissions | claude line tests/cli.rs:9713-9735 (`--permission-mode auto`, `--add-dir` Root and tmp); codex line tests/cli.rs:9884-9902 (`--approve-for-me`, `--add-dir`), resume 9907-9929 (sandbox, approval and writable roots as `-c`). See Disputed for `-s` |
| 6 preparation note in `dev` and `status` | `crew_status_names_the_agent_of_each_document` tests/cli.rs:10018-10019 (already open), 10051 (not needed / needed), `Preparation:` line in the same test |
| 7 loop, extra auditors from the profile, one without file | tests/cli.rs:9831/9855 (extra auditor settings from `audit.extra`), 9547 (`Extra auditors: 1` without file); the choice itself is in `supervisor.md` steps 3-5 (agent text, not testable) |
| 8 sessions: start at once, wait, question, answer, attach, second start refused, stop | tests/cli.rs:9673 (start returns in <10 s while the fake sleeps 300 s), 9685 (question), 9696 (answer appended), 9761 (resume: same agent, same session id), 9776 (second start refused), 9780 (`running`), 9788 (work attaches to the running session), 9799 (stop kills the fake and its child), 9815 (ended with code and log end) |
| 9 `--rounds` and attach after crash | `crew_work_keeps_its_run_and_round_limit` tests/cli.rs:9967 (attach keeps run and counter `1 of 1`), 9973 (limit refusal stops the run), 9977 (new run counts from 0) |
| 10 supervisor and configurator limits | `supervisor.md` "Limits", `config.md` "Limits"; configurator writes nothing itself tests/cli.rs:9294, 10091 |
| 11 `status` agent/model or `by hand` | tests/cli.rs:10033 (`[claude, sonnet, medium]`, `[codex, gpt-x, high]`, `[by hand]`) |
| 12 texts | `crew_shows_people_only_the_usage_forms` tests/cli.rs:11089 (internal forms not in the hint), every `blt-crew ...` in README/SKILL is a usage or internal form; `crew_has_no_subtask_rules` passes |
| 13 tests | the tests above; extra auditor numbering tests/cli.rs:9848 (existing `audit-3.md` refused, `audit-2.md` not made by `--extra 3`); `sessions.jsonl` one line per session tests/cli.rs:9948; temporary directory removed tests/cli.rs:9764 |
| 14 gates | see Checks run |

## Checks run

- `cargo fmt --check`: no output, exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: 11 + 118 passed, 0 failed.
- By hand with real agents, on this machine (Linux 6.12, Debian 12, Claude Code 2.1.332, codex-cli 0.172.0), 2026-11-30:
  - `crew/bin/crew session probe claude haiku low`: first `failed`: `"Run this shell command…" was read as a value of --add-dir`. After adding `--` before the prompt: `probe claude, haiku, low: ok`. So `--permission-mode auto` works in `-p`.
  - `crew/bin/crew session probe claude no-such-model-xyz low`: `failed (exit code 1)`, "There's an issue with the selected model".
  - `crew/bin/crew session probe codex gpt-5.1-codex-mini low`: first `the argument '--sandbox <SANDBOX_MODE>' cannot be used with '--approve-for-me'`; then, outside git, `Not inside a trusted directory and --skip-git-repo-check was not specified`; after both fixes: `failed (exit code 1)`, "The 'gpt-5.1-codex-mini' model is not supported when using Codex with a ChatGPT account" (a rejected model is reported).
  - `crew/bin/crew session probe codex gpt-6.2-astra low`: `ok`. So on this machine the Codex workspace-write sandbox with `--approve-for-me` runs commands (the architect's `bwrap` failure was with `codex sandbox -P :workspace`). Cargo inside the Codex sandbox was not checked.
  - D14: `codex exec --json --skip-git-repo-check --approve-for-me` with a command that prints only `thread-set` or `thread-unset`: the output has `thread-set`, so `CODEX_THREAD_ID` is set in Codex shell commands. A run with `-s danger-full-access` for the same check was refused by this session's permission check and not run.
  - `claude -p --model haiku "/blt-crew flow\n<more text>"` ran `flow` correctly, but it did not show whether the extra text went into the skill's arguments. So for `claude` the `supervised.md` text goes in `--append-system-prompt`, and the prompt is only the skill call (D10 detail changed; codex keeps the text after the call).
- Smoke run by hand with a fake `claude` in `tmp/` (removed): question, answer, resume, attach, stop, profile check, `config` header.
- Not checked by hand: a full real role session (dev, audit, close) started by `session start`, and `work` driven by a real supervisor agent.

## Disputed

- Point 5 says `codex -s workspace-write --approve-for-me`. codex-cli 0.172.0 refuses these two flags together (exit 2, see Checks run); `--approve-for-me` alone sets the workspace-write sandbox with automatic review. The code uses `--approve-for-me` alone. The contract text of point 5 needs the person's yes to change to that.
- Not in the contract, added for real runs: `--skip-git-repo-check` for codex (start and resume), and `--` before the claude prompt.
- `session wait ID` has an optional `--timeout SECONDS` (default 540), so tests can see `running` without waiting 9 minutes. It is listed in the internal forms.
- Point 11: the marks are in `blt-crew status ID` (the round list), not in `blt-crew status ID ROUND`.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b35
Branch: b35-add-the-supervisor-role-that-runs-the-blt-crew-loop
Fingerprint: HEAD f49d7ff7518b14b4063d7342c23bedaa178f473e diff 2ee31d26041e untracked 520d5d05654f
