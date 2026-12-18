# Audit: B196, round 04 (lead)

## Verdict

changes needed

## Code state

Matches the handoff (HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff d1c2a2db10fa untracked e69de29bb2d1).

## Findings

### lead-1 (P1) A null project setting picks the wrong Pi session directory

- Kind: normal use
- Where: `src/loop/report/transcript.rs:69-88`
- Problem: `pi_settings_session_dir` treats a null `sessionDir` as a missing key. Pi 1.10.0 uses the default session directory when the project sets `sessionDir` to null, even if the agent settings name another directory.
- Reproduce: Unset `PI_CODING_AGENT_SESSION_DIR`. Set `{"sessionDir":"agent-sessions"}` in the agent settings and `{"sessionDir":null}` in the project settings. In a scratch project, Pi's `SettingsManager` and `SessionManager` chose `<agent dir>/sessions/<project>` with input count `7`. With a test session for the same ID in `agent-sessions`, `blt-loop report` showed `9 4 5 6` from that directory.
- Expected: Show `7 4 5 6` from the default directory. A missing key still uses the agent setting.

### lead-2 (P1) A UTF-8 BOM hides the Pi settings from the report

- Kind: normal use
- Where: `src/loop/report/transcript.rs:69-73`
- Problem: Pi reads settings files that start with a UTF-8 byte order mark (BOM). Billet treats them as invalid JSON and can report counts from another directory.
- Reproduce: Use the same scratch project and write a UTF-8 BOM followed by `{"sessionDir":"env-sessions"}` in `.pi/settings.json`. Keep `PI_CODING_AGENT_SESSION_DIR` unset. Pi's settings and session managers chose `env-sessions`. `blt-loop report` showed `9 4 5 6` from `agent-sessions` instead of `8 4 5 6` from `env-sessions`.
- Expected: Read settings with or without a UTF-8 BOM, in both the agent and project files, and use Pi's chosen directory.

### lead-3 (P1) The installer fails with a bare relative Pi agent directory

- Kind: normal use
- Where: `loop/install.sh:11-16,310-328`, `src/loop/skill.rs:529-534,1262-1286`
- Problem: Pi resolves relative agent directories from its working directory. The installer passes a bare relative path to the skill writer, which fails to write the skill.
- Reproduce: In the scratch project that will run the roles, run `PI_CODING_AGENT_DIR=relative-agent /config/workspace/Billet-b196/loop/install.sh --pi` with the built commands on `PATH`. It exits `1` with `cannot write new files: No such file or directory` and leaves no skill. `./relative-agent` installs in the installer's working directory, but a role started in a different root with that same value exits `2` because the skill is missing there.
- Expected: `relative-agent` and `./relative-agent` both install, allow a role to start, and allow removal when used in the same issue root. Explain the working directory rule for runs from different roots.

## Verified claims

- Used report 2. It had no findings. Its two open checks on null settings and relative paths are now findings `lead-1` and `lead-3`. There were no contract note IDs in the issue or handoff.
- Round 03 D1: `src/loop/report/transcript.rs:69-88` and the two `loop_report_reads_pi_supervisor_tokens_from_*session_dir_setting` tests passed. The assertions cover the agent setting, a project setting that wins, and an empty project value. A scratch probe with Pi 1.10.0's settings and session managers and `blt-loop report` showed `7 4 5 6` for an empty project value, `8 4 5 6` for the environment override, and `9 4 5 6` for a missing project key. `loop/README.md:404-410` names those rules.
- Round 03 D2: `loop/install.sh:11-16,255,284,313`, `src/loop/skill.rs:506-534` and `src/loop/config.rs:785-818` expand the home form for the paths they use. `loop_pi_agent_dir_home_form_installs_checks_and_removes` and `pi_skill_file_checks_own_and_agents_fallback` passed. The CLI test checks install, the `work` start check, and uninstall. A scratch probe also installed and removed an alias with `PI_CODING_AGENT_DIR='~/agent'`. `loop/README.md:1058-1060` names the home form.
- Round 03 D3: `loop/SKILL.md:15-24` names both paths and tells Pi to use the one with `bin/loop`. `loop_install_places_the_pi_skill_when_needed` passed: its two `flow` calls use the installed fallback with no `blt-loop` on `PATH`, first with only Pi's copy and then with only the shared copy.
- The `loop_sessions_run_pi` test passed. It checks the Pi profile, launch and resume. `README.md:709-722` names Pi.
- Gates passed: `cargo fmt --all -- --check`, `git diff --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`. Both full test runs had 14, 74, 798 and 23 passes, with one test ignored.
- Mutants in scratch copies: treating an empty project value as absent failed the project report test (`9` instead of `7`); sending the default agent directory to install failed the home-form install test (skill missing in the custom directory); picking the shared copy when both copies exist failed the skill path unit test. D3 is skill text checked by the fallback test. The new findings were checked by probes, not mutants.

## Not verified

- Windows paths and native PowerShell install. Run the Windows install and start checks on Windows.
- No live model call. The issue records the person's Pi trial; this audit used local Pi code and stub role tests.
