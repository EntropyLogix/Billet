# Audit: B196, round 04 (2)

## Verdict

accepted

## Code state

Matches the handoff (HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff d1c2a2db10fa untracked e69de29bb2d1).

## Findings

None.

## Verified claims

- Reports used: none. `blt-loop status B196` showed only the lead report in progress and no other auditor report.
- Previous decision (round 03):
  - D1: `src/loop/report/transcript.rs:69` (`pi_settings_session_dir`) returns `Some(None)` for an empty project `sessionDir`; `:76` (`pi_session_dir`) checks `PI_CODING_AGENT_SESSION_DIR` first, then the project setting, then the agent setting, then `<agent dir>/sessions`. `tests/cli.rs:36414` `loop_report_reads_pi_supervisor_tokens_from_project_session_dir_setting` passed: the project `project-sessions` setting and the agent `agent-sessions` setting give supervisor cells `3 4 5 6`; an empty project value with the agent setting present gives `7 4 5 6`. `tests/cli.rs:36343` `loop_report_reads_pi_supervisor_tokens_from_session_dir_setting` passed. Pi 1.10.0 source read: `dist/core/settings-manager.js:556` (`getSessionDir`) and `dist/main.js:607-609` pass the empty project value to `SessionManager.create`, whose constructor at `dist/core/session-manager.js:663-671` uses the default `<agent dir>/sessions` directory. Probe: with the empty project value and the agent setting present, `PI_CODING_AGENT_SESSION_DIR=env-sessions` gave supervisor cells `8 4 5 6` (the environment override wins). `loop/README.md:404-410` names the rule.
  - D2: `loop/install.sh:11-16` expands `~` and `~/` in `PI_CODING_AGENT_DIR`; `:255`, `:284`, `:313` pass the expanded path. `src/loop/skill.rs:506` (`expand_home`) and `:529` (`pi_skills`), and `src/loop/config.rs:785` (`pi_skill_file`) expand `~` and `~/` (and `~\` on Windows). `tests/cli.rs:18417` `loop_pi_agent_dir_home_form_installs_checks_and_removes` passed: with `PI_CODING_AGENT_DIR='~/other-agent'`, `loop/install.sh --pi` installs `$HOME/other-agent/skills/blt-loop`, `work` with `AI_AGENT=pi` and the same home form starts, and `--pi --uninstall` removes the skill. Unit test `pi_skill_file_checks_own_and_agents_fallback` passed (home-form assertion at `src/loop/config.rs:1600-1605`). Probe: the same install, `work` start and uninstall passed with `PI_CODING_AGENT_DIR='~'` at `$HOME/skills/blt-loop`; its SKILL.md line contains `- Pi: \`~/skills/blt-loop\``.
  - D3: `loop/SKILL.md:15-24` names both Pi paths and says to use the path with a `bin/loop` file. `tests/cli.rs:33083` `loop_install_places_the_pi_skill_when_needed` passed: the Pi-only copy ran its fallback with an empty `PATH`; after `--codex` then `--pi` in the same home only the shared copy existed and its fallback ran `flow`. Probe: with `PI_CODING_AGENT_DIR='~/other-agent'`, `--codex` then `--pi` installed only the shared copy, its Pi line showed both paths, and the shared fallback ran `flow` with no `blt-loop` on `PATH`.
- Handoff claims: every line reference matches the files (`src/loop/report/transcript.rs:69,76`; `src/loop/config.rs:785,1600-1605`; `src/loop/skill.rs:506,529`; `loop/install.sh:11,255,284,313`; `loop/SKILL.md:15-24`; `loop/README.md:404-410`; `tests/cli.rs:18417,33083,36343,36414`). Contract notes: `None` in the handoff; no contract note ID to check.
- Gates from README: `cargo fmt --all -- --check` exit 0; `git diff --check` exit 0; `cargo clippy --quiet --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14, 74, 798 passed with 1 ignored, 23 passed); `cargo +1.89 test --locked --quiet` exit 0 (same counts).
- Mutants in a scratch copy, each run only against the tests for that point, all caught:
  - M1 (D1) `src/loop/report/transcript.rs`: treated an empty project `sessionDir` as a missing key. `loop_report_reads_pi_supervisor_tokens_from_project_session_dir_setting` failed (exit 101, supervisor cells `9 4 5 6` instead of `7 4 5 6`).
  - M2 (D2) `src/loop/config.rs`: removed the `~/` expansion in `pi_skill_file`. `loop_pi_agent_dir_home_form_installs_checks_and_removes` failed (exit 101, `has no blt-loop skill (~/other-agent/skills/blt-loop/SKILL.md is missing)`).
  - Points without mutants: D3 is a skill instruction and documentation point (text and configuration) and needs none.

## Not verified

- Windows path handling (`~\` and drive paths) and `install.ps1`: only Linux is available here. Confirm with the Windows tests on Windows.
- An explicit `sessionDir: null` in project settings with a non-empty agent `sessionDir`: `pi_settings_session_dir` treats null as a missing key and uses the agent setting, while Pi 1.10.0 merges null over the agent setting and selects the default directory. Confirm with real Pi and `blt-loop report`.
- A relative `PI_CODING_AGENT_DIR` value: install uses the installer's current directory, while the start check and Pi resolve the path from the issue root. Confirm with install from another directory, then a role start and real Pi.
