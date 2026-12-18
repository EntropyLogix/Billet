# Handoff: B196, round 04

## Summary

Fixed the three round-03 decision items: an empty project `sessionDir` now selects the Pi default directory, `PI_CODING_AGENT_DIR` accepts the `~/` home form in install, removal and start checks, and the Pi skill line names the shared copy as a fallback too.

## Changes

- `src/loop/report/transcript.rs`: `pi_settings_session_dir` now tells a missing `sessionDir` key from an empty value; `pi_session_dir` uses `<agent dir>/sessions` for an empty project value and keeps the environment override and the agent fallback when the project key is missing.
- `src/loop/config.rs`: `pi_skill_file` expands a leading `~/` and `~` in `PI_CODING_AGENT_DIR` with `HOME`; unit test checks the home form.
- `src/loop/skill.rs`: `expand_home` and `pi_skills` expand a leading `~/` and `~` in the Pi agent directory with the install home.
- `loop/install.sh`: expands `~/` and `~` in `PI_CODING_AGENT_DIR` for the shell paths and passes the expanded path to install, uninstall and remove-alias.
- `loop/SKILL.md`: the Pi path line lists both `~/.pi/agent/skills/blt-loop` and `~/.agents/skills/blt-loop`; the text says to use the line with a `bin/loop` file.
- `loop/README.md`: names the empty project `sessionDir` rule and the `~/` home form.
- `tests/cli.rs`: project session-dir test adds the empty project value case; new home-form install, role start and removal test; Pi install test runs the fallback from both the Pi-only and shared copies with no `blt-loop` on `PATH`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1): empty project `sessionDir` uses the Pi default directory | `src/loop/report/transcript.rs:69` (`pi_settings_session_dir`), `:76` (`pi_session_dir`); `tests/cli.rs:36414` `loop_report_reads_pi_supervisor_tokens_from_project_session_dir_setting` passed: project `{"sessionDir":""}` with agent `{"sessionDir":"agent-sessions"}` and no env override reads `<agent dir>/sessions` and gives supervisor cells `7 4 5 6`; project `project-sessions` gives `3 4 5 6`; `tests/cli.rs:36343` `loop_report_reads_pi_supervisor_tokens_from_session_dir_setting` passed for the agent setting with no project key; `loop/README.md:404-410` names the rule. |
| D2 (lead-2): home form of `PI_CODING_AGENT_DIR` works in install, start check and removal | `loop/install.sh:11` expands `~/`; `:255`, `:284`, `:313` pass the expanded path; `src/loop/skill.rs:506` (`expand_home`), `:529` (`pi_skills`); `src/loop/config.rs:785` (`pi_skill_file`), `:1601` home-form assertion in `pi_skill_file_checks_own_and_agents_fallback` passed; `tests/cli.rs:18417` `loop_pi_agent_dir_home_form_installs_checks_and_removes` passed: `loop/install.sh --pi` with `PI_CODING_AGENT_DIR='~/other-agent'` installs `$HOME/other-agent/skills/blt-loop`, `work` with `AI_AGENT=pi` and the same home form starts, and `--pi --uninstall` removes the skill. |
| D3 (lead-3): Pi fallback works from the shared copy and the Pi-only copy | `loop/SKILL.md:15-24` names both Pi paths and selects the one with `bin/loop`; `tests/cli.rs:33083` `loop_install_places_the_pi_skill_when_needed` passed: the Pi-only copy runs its installed fallback with an empty `PATH`, then a fresh home after `--codex` then `--pi` has only the shared copy and its fallback runs `flow` with no `blt-loop` on `PATH`. |
| Gates from README | `cargo fmt --all -- --check` exit 0; `cargo clippy --quiet --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14, 74, 798 passed with 1 ignored, 23 passed); `cargo +1.89 test --locked --quiet` exit 0 (same counts); `git diff --check` exit 0. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0 (14 + 74 + 798 passed, 1 ignored + 23 passed)
- `cargo +1.89 test --locked --quiet`: exit 0 (14 + 74 + 798 passed, 1 ignored + 23 passed)
- `git diff --check`: exit 0

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b196
Branch: b196-try-the-pi-coding-agent-as-a-blt-loop-agent
Fingerprint: HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff d1c2a2db10fa untracked e69de29bb2d1
