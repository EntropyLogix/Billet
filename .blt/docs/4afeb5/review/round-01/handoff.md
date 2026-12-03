# Handoff: B65, round 01

## Summary

The loop file gets the optional key `"invoke"` (`off`, `here`, `session`);
`"supervisor"` becomes optional. New internal forms `blt-loop invoke` and
`blt-loop session one ID ROLE [--extra [N]]`. `SKILL.md` sends an agent
that loaded the skill itself to `blt-loop invoke`; the rules are in
`roles/invoke-off.md` and `roles/invoke.md`. A new session never reuses the
number of an existing question file. Docs in `loop/README.md` (new section
"Roles from words") and `README.md`. All texts for agents in short Basic
English, as the person asked in this session.

## Changes

- `loop/bin/loop`:
  - `usage`: heading `Internal forms, for agents, not for people:`, new
    forms `invoke` and `session one ID ROLE [--extra [N]]` (decision 13).
  - `LOOP_FILTER`: top-level keys `invoke` and `supervisor`, both optional;
    problem `invoke: unknown value <json>; use "off", "here" or "session"`
    (decision 8).
  - `read_loop_file`: also sets `LOOP_INVOKE` and `LOOP_SUPERVISOR` for a
    valid file.
  - New `role_invoke` (decisions 18, 19, 20) and the `invoke` case.
  - `role_config`: the `Loop file:` line of decision 16.
  - New `choose_roles` (roles table from the profile or the own agent,
    `--profile` refusal without `"supervisor"`, own-agent refusals that name
    the file; decisions 8, 19), `loop_file_refusal`, `new_run KIND LIMIT`
    (roles file, removal of `$STATE/sessions`, run file with `kind=`),
    `run_kind`, `wait_or_stop`. `role_work` uses them and refuses during a
    running `kind=one` run (decision 17).
  - `session_start` split into `role_checks` (form, role, extra, number,
    roles table as argument), `prepare_dev` and `session_launch`.
    `session start` keeps its order and texts; `need_run` refuses a
    `kind=one` run.
  - New `session_one`: the order of decision 22 (usage, load, file
    problems, gate, agents, no running run, role checks against the default
    profile's table, `already exists` unless `recorded_failure`, `dev`
    preparation, then `new_run one 1` and `session_launch` in a subshell
    that sets the run `state=ended` when it fails).
  - New `recorded_failure` (last `sessions.jsonl` line of role and round
    with an exit of digits, not `0`; decision 23) and `free_auditor`
    (`--extra` without N; decision 6).
  - `session_report`: a `kind=one` run is set `ended` when its session is
    reported ended without a pending question. `session_stop`: line
    `The run of ID is stopped.` for a `kind=one` run.
  - `new_session_dir` + `question_file_taken`: skip NN when
    `questions/NN-*.md` exists (decision 12).
  - `role_session`: `one` form and the two usage refusals of decision 21.
- `loop/roles/invoke-off.md`, `loop/roles/invoke.md`: new rule files.
- `loop/roles/supervised.md`: new first line (decision 14).
- `loop/roles/config.md`: `invoke` and optional `supervisor` in "The loop
  file", a step that asks for the invoke value.
- `loop/SKILL.md`: description, "You loaded the skill yourself", "The
  exceptions" names the agent that `invoke` lets start a role.
- `loop/README.md`: line in `## The loop`, new section `## Roles from
  words`, loop file part (who reads it, optional keys, `--profile`),
  internal forms (`invoke`, `session one`), "Role sessions", Install
  paragraph, Layout (`roles/`).
- `README.md`: blt-loop part names the setting and links to
  `loop/README.md#roles-from-words`.
- `tests/cli.rs`: four new tests, `run_snapshot`, `run_value`,
  `solo_loop_file`; changed `loop_shows_people_only_the_usage_forms` and
  `loop_config_shows_the_loop_file_and_probes_agents`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Setting: `"invoke"` values, `off` without key/file/with problem | `tests/cli.rs:11562` `loop_invoke_prints_the_value_and_its_rules`: lines for no file, no key, `off`, `here`, `session`, problem |
| `"supervisor"` optional; `{}` and only `"invoke"` valid | `tests/cli.rs:11642` `loop_file_with_invoke_and_without_supervisor`: `config` lines at :11648 and `{}` |
| `work --profile NAME` without `"supervisor"` refusal | `tests/cli.rs:11678` |
| Own-agent refusal names the file (`work`) | `tests/cli.rs:11642` (refusal `the loop file F has no "supervisor" key, and blt-loop cannot tell ...`) |
| `work` with only `"invoke"` runs as without the file | `tests/cli.rs:11642`: `Profile: none: every role runs in claude ...`, `Extra auditors: 1`, `session start dev` with default model and effort |
| Unknown `"invoke"` value is a problem in `work` and `config` | `tests/cli.rs:11671` (`work`), `config` line just above it |
| `config` `Loop file:` line, both forms | `tests/cli.rs:11648` (`invoke: here, profiles: none`), `:11660` (`invoke: session, profiles: mixed, lone, other; default: mixed`), `:12754` (`invoke: off (not set), ...`) |
| `blt-loop invoke` exact `Invoke:` lines and rule file | `tests/cli.rs:11562`-`:11636` |
| `here` with a profile agent not on PATH still prints `here` | `tests/cli.rs:11622` |
| `invoke x` → `usage: blt-loop invoke`, exit 2 | `tests/cli.rs:11636` |
| `invoke` without `jq` refuses | not verified by a test; code: `role_invoke` checks `command -v jq` first |
| `session one` refused with `off` (no file, no key, `"off"`) | `tests/cli.rs:11738` `loop_session_one_runs_one_role`, first three refusals |
| `session one` refused for a file with problems and agent problems; own agent without `"supervisor"` (texts, `Next: ... ask for the role again`) | `tests/cli.rs:11945` `loop_session_one_checks_the_loop_file_and_the_agents`, `:11978` |
| Starts with default profile's agent, model, effort | `tests/cli.rs:11767` (`01-dev (claude, sonnet, medium)`), `--model`/`--effort` args checked after `:11812` |
| Run file `kind=one`, `limit=1`, `base` | `tests/cli.rs:11738` (assert on the run file after the start) |
| Question and answer go through; run stays running with a pending question | `tests/cli.rs:11738` (`question for the person`, `run_value ... "running"`, `session answer`) |
| After the end the run is ended, no other session started | `tests/cli.rs:11810`, `:11812` (2 calls: start and resume) |
| Second `session one` of same role and round after the run ended | `tests/cli.rs:11838` (second `01-dev` starts) |
| New session skips a number whose question file exists | `tests/cli.rs:11838` (`02-dev.md` after `01-dev.md`) |
| Failed extra auditor (exit 1, `audit-2.md` left) starts again with `--extra` (takes 2) and `--extra 2`; report kept | `tests/cli.rs:11868`-`:11890` |
| `audit-2.md` of an auditor that did not fail is refused | `tests/cli.rs:11896` |
| `--extra` without N takes next free number; number outside profile refused | `tests/cli.rs:11901` (takes 3, refused), `--extra 5` refused just below |
| Refused `session one` changes nothing (run file, roles file, `$STATE/sessions`) | `tests/cli.rs:11738`: `run_snapshot` equal before/after the `close` on open issue, `--extra` on claimed issue, `close` on claimed issue, `already exists`, `--extra` outside profile |
| `--extra` without N on an issue not in review: text of `session start` | `tests/cli.rs:11851` |
| After refusals, `work` and next `session one` are not refused for a running run | `tests/cli.rs:11917` (lead starts), `work` after it shows `Run:   new` |
| Refused during a running run; `work` and `session start` refused during a one-role run, with `Next:` | `tests/cli.rs:11790`, `:11796`, `:11801` |
| `session stop` of a one-role run: `The run of ID is stopped.`; `work` run line unchanged | `tests/cli.rs:11922`; last assert of the same test for a `work` run |
| `session x ID` refusal text | `tests/cli.rs:11990` |
| `usage: blt-loop session start\|one\|wait\|answer\|stop\|probe ...` | not verified by a test (contract: no existing test, only the second refusal is tested); code: `role_session` |
| `roles/supervised.md` new first line | `tests/cli.rs:11826` (rendered system prompt of a `session one` session) |
| Usage heading, internal forms list, guards, nested optional spelling | `tests/cli.rs:13811` `loop_shows_people_only_the_usage_forms`: list, spellings at `:13879`, `SKILL.md` sentence at `:13892`, no "Never start a role (" in `SKILL.md`, `invoke-off.md` sentence, `invoke.md` sentences at `:13909` (file checked with `{{LOOP}}` read as `blt-loop`) |
| Without `"invoke"` nothing else changes; all other existing tests pass unchanged | `cargo test --locked`: all pass; only the two tests named in the contract changed |
| Docs: `loop/README.md`, `README.md` | read in diff; README code spans checked by `loop_shows_people_only_the_usage_forms`; `flow` test passes |
| Agent reads a request in words as meant | not verified (depends on the agent) |

## Checks run

- `cargo fmt --all -- --check`: ok.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked`: exit 0 (lib 11 passed, cli 184 passed).
- Manual: `XDG_CONFIG_HOME=<tmp> loop/bin/loop invoke` for no file, a file
  with problems, `{"invoke":"here"}`, and `invoke x` (exit 2).

## Disputed

- Decision 15 says `roles/invoke.md` has "Never start the next step of the
  loop yourself; that is `blt-loop work ID`." The file writes the command as
  `{{LOOP}} work ID`, as the other role files do, so the agent gets the
  path when `blt-loop` is not on PATH. The test reads the file with
  `{{LOOP}}` as `blt-loop`, and a second test checks the rendered output of
  `blt-loop invoke` (`tests/cli.rs:11609`).
- In `session start`, the `dev` preparation now comes before the
  `audit-N.md` template. The two never happen in the same call (one is
  `dev`, the other `audit --extra`), so the behavior is the same.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b65
Branch: b65-let-an-agent-start-a-blt-loop-role-when-the-person-asks-in-words
Fingerprint: HEAD 94482ce65ff4b1389ace36fe9909aed85feae5e5 diff 3b4ce4dbf097 untracked 751b466a5cc0
