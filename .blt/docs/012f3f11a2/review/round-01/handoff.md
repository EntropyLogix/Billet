# Handoff: B171, round 01

## Summary

Added OpenCode as an agent for blt-loop profiles, role sessions, probes, token reporting and the skill installer.

## Changes

- `opencode` is accepted in loop file profiles and `supervisor.default`; its model and effort are passed as `--model MODEL#EFFORT`.
- `session start` and `session one` run `opencode run --auto --format json`, with prompt `@blt-loop ROLE ID` plus the supervised text. The worker reads `sessionID` from the JSON log, and `session answer` resumes with `--session ID`.
- `session probe` accepts `opencode`.
- `report` reads OpenCode `step_finish` events from the session log: input, output plus reasoning, cache read and cache write.
- The installer has `--opencode` and writes `${XDG_CONFIG_HOME:-~/.config}/opencode/skills/blt-loop` when OpenCode does not already find the skill in `~/.claude/skills/blt-loop` or `~/.agents/skills/blt-loop`. The root installers pass `opencode` in the agent list.
- Updated `loop/README.md`, `loop/SKILL.md`, `loop/roles/config.md`, `README.md`, and the affected snapshots. The profile example uses neutral names.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `opencode` is a profile agent with model and effort variant | `src/loop/config.rs:960` test `opencode_is_a_known_profile_agent` passes with a profile and default map using `opencode`. `tests/cli.rs:13492` `loop_sessions_run_opencode` checks `config --show` shows `dev opencode, provider/model, high` and the session call has `--model provider/model#high`. |
| Role session starts, ends and fails in OpenCode | `tests/cli.rs:13492` `loop_sessions_run_opencode`: start checks `Started: 01-dev (opencode, provider/model, high)`, question and `--session` resume, then `ended, exit code 0`; failed run reports `01-dev: ended, exit code 1` with the error log line. |
| Probe checks an OpenCode model | `tests/cli.rs:13622` `loop_probe_runs_opencode`: returns `probe opencode, provider/model, high: ok` and `probe opencode, provider/model, default effort: ok`; calls start `run --auto --format json --model provider/model#high` and `--model provider/model`; prompt contains the printf probe command. |
| Report counts OpenCode sessions, time and tokens | `tests/cli.rs:13492` `loop_sessions_run_opencode`: the dev report row has token cells `20 16 14 4` after two session parts, with one session row and its time. |
| Installer puts the skill where OpenCode finds it if it does not already | `tests/cli.rs:27111` `loop_install_places_the_opencode_skill_when_needed`: `--opencode` with `XDG_CONFIG_HOME` installs `opencode/skills/blt-loop`, rewrites the OpenCode path and allowed-tools, `--uninstall` removes it, and after `--codex` no extra OpenCode copy is added. `tests/cli.rs:26740` `loop_install_and_uninstall` also covers the default OpenCode skill. |
| `loop/README.md` names OpenCode with the other agents | `loop/README.md` lines 32-35, 68, 137, 152-188, 210-230, 345-364, 773-802; profile example uses neutral names `model-main`, `model-codex`, `model-fast`, `provider/model`. Prompt snapshot tests in `cargo test --quiet --locked` passed. |
| Gates from the README | `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, and `cargo test --quiet --locked` all exited 0. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --quiet --locked`: passed (exit 0; 14 lib, 48, 580 CLI, 23 prompt/snapshot tests; 1 ignored).
- `git diff --check`: passed (exit 0).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b171
Branch: b171-support-opencode-in-blt-loop
Fingerprint: HEAD 4f99d414ba652af7614a1daaf97772bbcdc07dc2 diff 0e73ff649610 untracked e69de29bb2d1
