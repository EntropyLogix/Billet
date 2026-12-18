# Handoff: B196, round 01

## Summary

Added `pi` as a blt-loop agent: profiles, sessions, probe, skill path, token report, installer support and docs.

## Changes

- `src/loop/session/process.rs`: pi runs `pi --mode json --session-id ID --model M --thinking E` at start and `--session ID` on resume. The prompt starts with `/skill:blt-loop ROLE ID` and then the supervised text.
- `src/loop/session.rs`: `pi` gets a generated session id, the skill call, probe support, own-agent detection, and session-answer checks.
- `src/loop/config.rs`: `pi` is a valid agent, `sessions` key and `supervisor.default` key. The skill path is `${PI_CODING_AGENT_DIR:-~/.pi/agent}/skills/blt-loop/SKILL.md`, then the `~/.agents` copy.
- `src/loop/report/transcript.rs`: pi tokens come from `message_end` events in the session log, and from `message` entries in `~/.pi/agent/sessions/...` for the supervisor. Columns use `usage.input`, `usage.output`, `usage.cacheRead`, `usage.cacheWrite`, `model` and `thinkingLevel`.
- `src/loop/skill.rs`, `loop/install.sh`, `install.sh`, `install.ps1`: `--pi`, `--pi-agent-dir`, `--display-pi`, pi skill install and removal, aliases and the `blt-loop` command link.
- `src/loop/work.rs`, `src/loop/receive/audit.rs`: pi supervisor session id from `PI_SESSION_ID`, and pi own-agent lookup.
- `loop/SKILL.md`, `loop/README.md`, `README.md`, `loop/roles/config.md`: pi invocation, model, effort, permissions, token sources, skill path and install options. Prompt snapshots updated.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `pi` is a valid loop-file agent, `sessions` key and `supervisor.default` key with non-empty effort | `src/loop/config.rs:245-250`, `src/loop/config.rs:344-350`, `src/loop/config.rs:418-424`; `src/loop/config.rs:1300` `pi_is_a_known_profile_agent` passes. |
| blt-loop starts a `pi` role with the session id, model and thinking level, resumes it, and records its agent and session | `src/loop/session/process.rs:241` pi arguments; `src/loop/session.rs:973` generated id; `src/loop/session.rs:1022` call `/skill:blt-loop`; `tests/cli.rs:18295` `loop_sessions_run_pi` passes, including start args, resume args, supervisor row, session row and failed run. |
| `blt-loop session probe pi` works | `src/loop/session.rs:1954` agent list and `src/loop/session.rs:1972` session id; `tests/cli.rs:18433` `loop_probe_runs_pi` passes with `--model provider/model --thinking high` and without `--thinking` for empty effort. |
| pi skill path lookup uses the pi agent directory, then `~/.agents` | `src/loop/config.rs:785` `pi_skill_file` and `src/loop/config.rs:843` arm; `src/loop/config.rs:1541` `pi_skill_file_checks_own_and_agents_fallback` passes; `tests/cli.rs:18234` `loop_work_without_a_loop_file_in_pi_and_its_skill_check` passes with `PI_CODING_AGENT=true`, `AI_AGENT=pi`, custom `PI_CODING_AGENT_DIR` and the `.agents` fallback. |
| Installer places and removes the pi skill, its alias and the command link | `src/loop/skill.rs:358`, `src/loop/skill.rs:508`, `src/loop/skill.rs:796`, `loop/install.sh:11-18`, `install.sh:225`, `install.ps1:101`; `tests/cli.rs:32853` `loop_install_places_the_pi_skill_when_needed` passes; updated `tests/cli.rs:32421`, `32735`, `32793`, `32910`, `33949` pass. |
| Report counts pi tokens and shows model and effort | `src/loop/report/transcript.rs:384`, `393`, `428`, `555`; `src/loop/report/transcript.rs:753` `pi_tokens_read_message_end_and_session_messages` passes; `tests/cli.rs:18295` checks the `dev` row cells `20 16 14 4` after two runs. |
| README, SKILL and config role text name pi, its invocation and its paths | `README.md:710`, `README.md:717`; `loop/README.md:33-35`, `221-223`, `230-247`, `1030-1060`; `loop/SKILL.md:5`, `23`, `32`; `loop/roles/config.md:51-55`, `78-79`; `cargo test --locked --quiet --test loop_prompts` passed 23 tests with updated `tests/snapshots/loop/flow/forms/expected.json` and `tests/snapshots/loop/config/forms/expected.json`. |
| README gates pass | `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --locked --quiet` and `git diff --check` all exited 0. Full test run: 902 passed, 1 ignored. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0 (902 passed, 1 ignored)
- `git diff --check`: exit 0

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b196
Branch: b196-try-the-pi-coding-agent-as-a-blt-loop-agent
Fingerprint: HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff 068a3a0029ce untracked e69de29bb2d1
