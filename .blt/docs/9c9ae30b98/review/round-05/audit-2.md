# Audit: B196, round 05 (2)

## Verdict

accepted

## Code state

Matches the handoff (HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff e424fcbf43e8 untracked e69de29bb2d1).

## Findings

None.

## Verified claims

- Reports used: none. `blt-loop status B196` showed only the lead report in progress and no other auditor report. Contract notes: `None` in the handoff and no contract note ID in the issue.
- Previous decision (round 04):
  - D1 (null project `sessionDir`): `src/loop/report/transcript.rs:69-78` maps `Value::Null` to `Some(None)` at line 74, and line 87 selects `<agent dir>/sessions`; line 88 still falls back to agent settings for a missing project key. Pi 1.10.0 source read: `dist/core/settings-manager.js:19-33` (`deepMergeObjects` keeps a null override), `:556-558` (`getSessionDir` returns null for a null setting), `dist/core/session-manager.js:663-673` (a falsy custom directory selects the default), and `dist/main.js:607-609`. `tests/cli.rs:36474` `loop_report_reads_pi_supervisor_tokens_from_project_session_dir_setting` passed: project `3` at lines 36526-36549, project wins over the agent setting at lines 36551-36579, empty project value gives default `7` at lines 36582-36607, null project value gives default `8` at lines 36619-36622, missing project key uses the agent setting `9` at lines 36624-36626, and the environment override gives `10` at lines 36628-36642. `tests/cli.rs:36403` `loop_report_reads_pi_supervisor_tokens_from_session_dir_setting` passed. Probe: Pi 1.10.0 `SettingsManager` and `SessionManager` chose the default directory for null and empty project values, the agent directory for a missing project key, and the project directory when present. Probe: `blt-loop report` in a scratch project with a BOM and `{"sessionDir":null}` in `.pi/settings.json` and a non-empty agent setting showed supervisor input `42` from the default directory, not `43` from the agent directory; with the project file removed it showed `43`; with a relative `PI_CODING_AGENT_DIR=relative-pi` and a relative `sessionDir` it showed `44`.
  - D2 (UTF-8 BOM): `src/loop/report/transcript.rs:70-72` strips one leading `\u{feff}` before parsing; Pi 1.10.0 `dist/utils/text.js:6-8` (`stripBom`) does the same. `tests/cli.rs:36647` `loop_report_reads_pi_settings_with_utf8_bom` passed: project BOM file gives input `11` at line 36715, and agent BOM file gives input `12` at line 36724. Probe: Pi 1.10.0 `SettingsManager` read BOM project and agent files, and read a BOM null project file as null; `blt-loop report` with a BOM agent settings file showed supervisor input `77`.
  - D3 (relative `PI_CODING_AGENT_DIR`): `loop/install.sh:11-17` resolves a relative value from `pwd` and passes `--pi-agent-dir=$PI_AGENT_DIR` to install, uninstall and remove-alias; `src/loop/skill.rs:529-542` (`pi_skills`) expands the home form and resolves a relative value from the current directory; `src/loop/config.rs:785-818` (`pi_skill_file`) and `:755-757` (`is_skill_file`) resolve a relative value from the issue root for the role start check; `loop/README.md:1056-1063` names the installer working directory rule and the issue root rule. `tests/cli.rs:18469` `loop_pi_agent_dir_relative_forms_install_check_and_remove` passed for `relative-agent` and `./relative-agent` (install, `work` start check, remove). `loop_pi_agent_dir_home_form_installs_checks_and_removes` and `loop_install_places_the_pi_skill_when_needed` passed. Probe: `PI_CODING_AGENT_DIR=sub/agent loop/install.sh --pi --alias=bl` installed both skills under `<project>/sub/agent/skills`, `--remove-alias` removed only the alias, and `--uninstall` removed the remaining skill. Probe: install from another directory then a start check in the issue root refused with `agent pi has no blt-loop skill (other-agent/skills/blt-loop/SKILL.md is missing)`, as the README rule says.
- Other contract points: the issue "Done when" items hold. `loop_sessions_run_pi`, `loop_probe_runs_pi`, `loop_work_without_a_loop_file_in_pi_and_its_skill_check`, `loop_cruise_uses_the_next_agent_after_a_pi_usage_limit`, `loop_cruise_uses_the_next_agent_after_a_pi_usage_limit_with_a_large_agent_end`, `loop_install_places_the_pi_skill_when_needed`, `pi_skill_file_checks_own_and_agents_fallback`, `pi_tokens_read_message_end_and_session_messages`, `pi_errors_are_found_before_a_large_agent_end_line` and `pi_role_failed_flags_only_non_limit_assistant_errors` passed in the full suite. `README.md:710,717,719` names Pi. `loop/README.md:33,1035,1040,1056-1070` names Pi.
- Handoff claims: every line reference matches the files (`src/loop/report/transcript.rs:69-78,70-72`; `src/loop/skill.rs:529-542`; `loop/install.sh:11-17`; `loop/README.md:1056-1063`; `tests/cli.rs:36403,36474,36647,18469`). The assertion lines match the handoff: project setting `3`, default `7`, null `8`, missing `9`, environment override `10`, BOM project `11`, BOM agent `12`.
- Gates from README: `cargo fmt --all -- --check` exit 0; `git diff --check` exit 0; `sh -n loop/install.sh` exit 0; `cargo clippy --locked --quiet --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14, 74, 800 passed with 1 ignored, 23 passed); `cargo +1.89 test --locked --quiet` exit 0 (same counts). `cargo test --locked --quiet loop_report_reads_pi` passed 3 tests; `cargo test --locked --quiet loop_pi_agent_dir` passed 2 tests.
- Mutants in a scratch copy, each run only against the test for that point, all caught:
  - M1 (D1) `src/loop/report/transcript.rs`: mapped a null project value to the relative path `sessions` instead of the default `<agent dir>/sessions`. `loop_report_reads_pi_supervisor_tokens_from_project_session_dir_setting` failed (exit 101, `n/a` instead of `8` at line 36622).
  - M2 (D2) `src/loop/report/transcript.rs`: kept BOM stripping for the project `.pi/settings.json` only and skipped it for the agent settings file. `loop_report_reads_pi_settings_with_utf8_bom` failed (exit 101, `n/a` instead of `12` at line 36724).
  - M3 (D3) `loop/install.sh`: resolved a relative agent directory from `$HOME` instead of `pwd`. `loop_pi_agent_dir_relative_forms_install_check_and_remove` failed (exit 101, skill missing in the project at line 18503).
  - M4 (D3) `loop/install.sh`: dropped `--pi-agent-dir` from the uninstall call. `loop_pi_agent_dir_relative_forms_install_check_and_remove` failed (exit 101, skill remained at line 18523).
  - M5 (D3) `src/loop/config.rs`: resolved a relative agent directory from `$HOME` instead of the issue root in `pi_skill_file`. `loop_pi_agent_dir_relative_forms_install_check_and_remove` failed (exit 101, `agent pi has no blt-loop skill` with the home path).
  - Points without mutants: the README text changes are text points and need none.

## Not verified

- Windows path forms (`~\`, drive and UNC paths) and `install.ps1` with a relative `PI_CODING_AGENT_DIR`: only Linux is available here. Confirm with the Windows installer and a role start on Windows.
- No live model call: the audit used Pi 1.10.0 source, local Pi settings and session managers, and stub agents. Confirm with a real Pi role session.
