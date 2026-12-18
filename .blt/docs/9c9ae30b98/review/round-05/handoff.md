# Handoff: B196, round 05

## Summary

Fixed the three round-04 decision items. A null project `sessionDir` now selects the Pi default session directory. A UTF-8 BOM in either Pi settings file is read. A relative `PI_CODING_AGENT_DIR` works for install, role start check, and removal from the same project.

## Changes

- `src/loop/report/transcript.rs`: `pi_settings_session_dir` strips a leading UTF-8 BOM before JSON parsing. It maps `sessionDir: null` to an explicit default directory choice, like an empty string. A missing key still falls back to agent settings.
- `loop/install.sh`: a relative `PI_CODING_AGENT_DIR` is resolved from the installer's working directory before install, uninstall, and remove-alias pass it on. Home and absolute forms stay as they are.
- `src/loop/skill.rs`: `pi_skills` resolves a relative Pi agent directory from the current directory before it adds `skills`.
- `loop/README.md`: names the installer working directory rule and the issue root rule for roles.
- `tests/cli.rs`: the project report test covers null, missing, empty, non-empty, and environment override cases. A new report test covers a BOM in the project and agent files. A new installer test covers both relative forms through install, `work` start check, and uninstall.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1): null project `sessionDir` uses the Pi default directory | `src/loop/report/transcript.rs:69-78` (`pi_settings_session_dir`; line 74 maps `Value::Null` to an explicit default). `tests/cli.rs:36474` `loop_report_reads_pi_supervisor_tokens_from_project_session_dir_setting` passed: non-empty project setting shows input `3` at lines 36526-36549; empty project setting shows default input `7` at lines 36582-36607; null project setting with agent setting shows default input `8` at lines 36619-36622; missing project key shows agent setting input `9` at lines 36624-36626; environment override shows input `10` at lines 36628-36642. `tests/cli.rs:36403` `loop_report_reads_pi_supervisor_tokens_from_session_dir_setting` passed for the agent setting. `cargo test --locked --quiet loop_report_reads_pi`: 3 passed. |
| D2 (lead-2): Pi settings with a UTF-8 BOM | `src/loop/report/transcript.rs:70-72` strips a leading BOM before parsing either settings file. `tests/cli.rs:36647` `loop_report_reads_pi_settings_with_utf8_bom` passed: project BOM file selects input `11` at line 36715, and agent BOM file with no project file selects input `12` at line 36724. |
| D3 (lead-3): relative `PI_CODING_AGENT_DIR` for install, role start check, and removal | `loop/install.sh:11-17` resolves a relative value from `pwd`; `src/loop/skill.rs:529-542` resolves a relative value from the current directory. `tests/cli.rs:18469` `loop_pi_agent_dir_relative_forms_install_check_and_remove` passed for `relative-agent` and `./relative-agent` in a fresh project: `--pi` writes `<project>/relative-agent/skills/blt-loop`, `work` with `AI_AGENT=pi` and the same value starts the role, and `--pi --uninstall` removes the skill from the project. `loop/README.md:1056-1063` names the installer working directory rule and the issue root rule. `loop_pi_agent_dir_home_form_installs_checks_and_removes` and `loop_install_places_the_pi_skill_when_needed` passed in the full suite. Windows forms not verified. |
| Gates from README | `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --quiet --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14, 74, 800 passed with 1 ignored, 23 passed); `cargo +1.89 test --locked --quiet` exit 0 (same counts); `git diff --check` exit 0. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0 (14 + 74 + 800 passed, 1 ignored + 23 passed)
- `cargo +1.89 test --locked --quiet`: exit 0 (14 + 74 + 800 passed, 1 ignored + 23 passed)
- `git diff --check`: exit 0
- `sh -n loop/install.sh`: exit 0
- `cargo test --locked --quiet loop_report_reads_pi`: exit 0 (3 passed)
- `cargo test --locked --quiet loop_pi_agent_dir`: exit 0 (2 passed)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b196
Branch: b196-try-the-pi-coding-agent-as-a-blt-loop-agent
Fingerprint: HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff e424fcbf43e8 untracked e69de29bb2d1
