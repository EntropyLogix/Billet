# Audit: B196, round 05 (lead)

## Verdict

changes needed

## Code state

Matches the handoff (HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff e424fcbf43e8 untracked e69de29bb2d1).

## Findings

### lead-1 (P1) Report misses the Pi supervisor's session file

- Kind: normal use
- Where: `src/loop/work.rs:140-170`, `src/loop/report.rs:935`, `src/loop/report/transcript.rs:80-92,607-610`.
- Problem: Pi gives its shell tools the exact file in `PI_SESSION_FILE` (`dist/core/tools/bash.js:160-175` in Pi 1.10.0). `work` saves only `PI_SESSION_ID`. `report` searches one directory from settings, the environment, or the default. It misses the file when Pi uses `--session-dir` without an environment override (Pi reads the flag first in `dist/main.js:606-610`).
- Reproduce: In a scratch project, use Pi 1.10.0 `SessionManager.create(root, customDir)` as for `--session-dir`. Append a user message and an assistant message with usage `42, 4, 5, 6` in the run window. Leave Pi's session directory settings and `PI_CODING_AGENT_SESSION_DIR` unset. Pass the manager's ID and file as `PI_SESSION_ID` and `PI_SESSION_FILE` to `blt-loop work B1` with `BLT_LOOP_INTERNAL=1`. Add a finished role row for that run and run `blt-loop report B1`. The probe got `n/a` in all four supervisor count cells. As a control, set `PI_CODING_AGENT_SESSION_DIR=customDir` for the report: the same run shows `42, 4, 5, 6`.
- Expected: The report shows `42, 4, 5, 6` without making the person set the session directory again, including when run later from a separate shell.

## Verified claims

- Used report 2 (`audit-2.md`), which had no findings. No other auditor report was in progress. The issue has no contract note IDs, and the handoff says `None`.
- Round 04 D1: `pi_settings_session_dir` maps null to an explicit default and `pi_session_dir` uses the agent setting only if the project key is missing or cannot be read. `loop_report_reads_pi_supervisor_tokens_from_project_session_dir_setting` passed. At `tests/cli.rs:36526-36642` it checks project `3` (also with an agent setting), empty project `7`, null project `8`, missing key `9`, and environment override `10`. The agent-only test passes and checks `3, 4, 5, 6` at `tests/cli.rs:36455-36469`.
- Round 04 D2: `src/loop/report/transcript.rs:69-78` strips the BOM before it parses either file. `loop_report_reads_pi_settings_with_utf8_bom` passed; the project and agent assertions at `tests/cli.rs:36715,36724` check `11` and `12`.
- Round 04 D3: `loop/install.sh:11-17` uses the installer's working directory; `src/loop/skill.rs:529-542` does so for the Rust installer, and `src/loop/config.rs:755-757,785-818` checks from the issue root. `loop_pi_agent_dir_relative_forms_install_check_and_remove` checks both forms and passes (`tests/cli.rs:18469-18525`). The home form and shared skill fallback tests also pass. A scratch probe with `PI_CODING_AGENT_DIR='./agent with spaces'` installed a skill and an alias, removed only the alias with `--remove-alias`, then removed the skill with `--uninstall`. `loop/README.md:1056-1063` states both working directory rules.
- The full suite covers Pi start and resume, skill choice, role token counts, failure and retry, and fallback at a usage limit (`tests/cli.rs:14342,14381,18356,18529,18723,33143`). `README.md:710-723` names Pi and its skill call. The supervisor directory tests pass, but do not cover the file Pi gives to its tool (lead-1).
- All checks passed: `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`, `git diff --check`, `sh -n loop/install.sh`, `cargo test --locked --quiet loop_report_reads_pi`, and `cargo test --locked --quiet loop_pi_agent_dir`.
- Mutants in a scratch copy, each checked by its named test: treating null as a root-relative `sessions` path was caught at `tests/cli.rs:36622` (`n/a` instead of `8`); stripping the BOM only in project settings was caught at `tests/cli.rs:36724` (`n/a` instead of `12`); dropping the Pi agent directory from uninstall was caught at `tests/cli.rs:18523` (skill left in place). The alias removal and the missed session file were checked by probes. The README text needs no mutant.

## Not verified

- Windows installer and path forms: run install, role start, and removal on Windows.
- No live model call. The session file probe used Pi's local session manager; role launch tests used stubs.
