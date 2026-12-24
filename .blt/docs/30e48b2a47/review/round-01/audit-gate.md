# Audit: B292, round 01 (gate)

## Verdict

changes needed

## Code state

The header `Code:` line matches the handoff (`HEAD 589cc5e2ebfa3df7d626672c0f68513e21b6ec77 diff 2f4d5db96499 untracked e69de29bb2d1`). `git status --short` in `/config/workspace/Billet-b292` shows the same seven modified files the handoff names: `README.md`, `src/loop/engine/driver.rs`, `src/loop/main.rs`, `src/loop/session.rs`, `src/loop/session/process.rs`, `src/loop/session/worker.rs`, `tests/cli.rs`. No other files changed. Probes and mutant copies ran in `/config/workspace/Billet/tmp/b292-audit` and were removed after.

## Findings

### gate-1 (P2) `prepare_dev` starts the `dev` call with no version check

- Kind: forced failure
- Where: `src/loop/session.rs:1222-1225` (`prepare_dev` waits at `BLT_LOOP_TEST_DEV_PREPARE_GATE`, takes `crate::start_path()`, and spawns it with `dev ID` without calling `check_program`), callers `src/loop/engine/driver.rs:2197,2296` and `src/loop/session.rs:1824,1990,1612`, test `tests/cli.rs:88523-88559`.
- Problem: The version checks in the callers run before the prepare wait or after the spawned `dev` process ends. `prepare_dev` itself never checks the program at the start path after the wait and before it spawns `dev`. If the program at the start path changes during that wait (the test gate, or the same race in normal use), the old engine or a manual `session start` runs the other-version program with `dev ID`. A real newer version then runs its `dev` command (claims the issue, makes the worktree) before the later check refuses. Architecture decision 2 asks for the check before the `dev` call in `prepare_dev`; Done when 2 says the engine starts no role with another version; Done when 6 says manual `session start` refuses with the same text and exit code 2.
- Reproduce: In an isolated copy, run the setup of `loop_session_start_refuses_when_program_has_another_version` (`blt-loop session start ID dev` from an installed copy with `BLT_LOOP_TEST_DEV_PREPARE_GATE=G`). Wait for `G/ready`. Replace the copy by rename with the executable script `#!/bin/sh` that appends `"$@"` to a marker file and prints `blt-loop 0.0.0`. Open the gate. The command exits 2 with the correct version reason, but the marker contains `dev B1` (the later `--version` check also appears). The existing test checks only exit code and stderr, so it passes and does not see the `dev` call.
- Expected: `prepare_dev` checks the program at the start path after its wait and immediately before it spawns `dev`. On another version, missing program or no version it refuses without spawning `dev`: manual `session start` and `session one` exit 2 with the same reason text; the engine writes a `failed` stop with the `Reason:` line and ends, with no claim or worktree change from the other-version `dev` process. A test replaces the program at `BLT_LOOP_TEST_DEV_PREPARE_GATE` and asserts the new program is never called with `dev`; the test fails on the round-01 code and passes with the fix.

### gate-2 (P2) Closer test accepts `Not committed:` for a same-version install

- Kind: normal use
- Where: `tests/cli.rs:88456-88472` (`assert_running_role_ends_after_install`, closer branch), product path `src/loop/session/worker.rs:170-197`; contract Done when 5 and architecture decision 4.
- Problem: The contract says a closer that ends after an install makes its commit (`Commit:` in its `result`), or writes `Not committed: REASON` when the program has another version. The closer test replaces the program with the same-version binary and asserts only that some `result` starts with `Commit: ` or `Not committed: `. It cannot tell a commit from a wrong result line, and no test covers the other-version closer branch (`Not committed:` with the version reason).
- Reproduce: In an isolated copy, change the closer result write in `src/loop/session/worker.rs` so that after `_commit` runs it writes `Not committed: fixed <status>` instead of the `_commit` line. Run `cargo test --test cli loop_engine_work_closer_commits_after_install` and `loop_engine_cruise_closer_commits_after_install`: both pass (exit 0). A probe that replaces the program with a `blt-loop 0.0.0` script while the closer runs shows the product writes `Not committed: blt-loop at PATH is version 0.0.0; this engine is version 1.5.7. Start the run again to use version 0.0.0.` in `result`, but no new test asserts that path.
- Expected: The same-version closer test requires `result` to start with `Commit: `, and a test with another version at the path while the closer runs requires `result` to start with `Not committed: ` and name the version reason while the work tree changes stay uncommitted. Both tests fail for a mutant that changes a successful commit result to `Not committed: ` and for a mutant that changes the other-version result to `Commit: `.

## Verified claims

### Gates and handoff checks

- `cargo fmt --check`: passed (exit 0).
- `cargo clippy --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --quiet`: passed (exit 0; CLI 1062 passed and 1 ignored, `loop_prompts` 23 passed, no failures).
- `grep -rn current_exe src/`: finds only `src/loop/main.rs:108`.
- Read the `README.md` paragraph and handoff Evidence row 8: the README text says same version goes on, another version stops with a reason and goes on after `answer ID again`, macOS behaves as Linux, and on Windows the install fails while an engine runs. The handoff states the same and gives the reason for macOS (`current_exe()` gives the path, not the file) and Windows (a running `.exe` cannot be replaced, so `install.ps1` and the skill rename fail).
- All 12 new B292 tests pass, and the changed `loop_work_engine_saves_a_real_failed_launch_after_info` passes: `loop_engine_{work,cruise}_starts_next_role_after_install_of_same_version`, `loop_engine_{work,cruise}_stops_on_other_version_after_install`, `loop_engine_stops_when_program_is_missing`, `loop_engine_stops_when_program_gives_no_version`, `loop_engine_{work,cruise}_takes_result_of_role_that_ran_during_install`, `loop_engine_{work,cruise}_closer_commits_after_install`, `loop_engine_failed_stop_names_a_start_failure_that_is_not_the_program`, `loop_session_start_refuses_when_program_has_another_version`.
- Read the new code in `src/loop/main.rs`, `src/loop/session/process.rs`, `src/loop/session.rs`, `src/loop/session/worker.rs` and `src/loop/engine/driver.rs`. No comments were added to code.

### Contract points

- Point 1 (same version after rename): read `main.rs:105-116` (`START_PATH` set once from the canonical `self_path`), `process.rs:531-532` (`detach` uses `start_path()`), `driver.rs:1771-1785` (`program_changed` sets `retired` and writes the stop). Both same-version tests pass. A probe that restores `env::current_exe()` in `detach` fails `loop_engine_work_starts_next_role_after_install_of_same_version` with `failed` stop `Reason: cannot start PATH: No such file or directory (os error 2)`. Mutant M1 (invert version equality) failed the work same-version test.
- Point 2 (other version): read `process.rs:494-529` (`check_program` texts and exact comparison), `driver.rs:1771-1785,2197,2296` (check before prepare and before launch), `driver.rs:117-152,176-200,300-375` (`retired` ends the engine without `end` file or `ended` state), `driver.rs:1748-1768` (`Reason:` before `Log: none`, `answer`/`stop` next commands). Both other-version tests pass; mutant M2 (drop the check after `pause_before_launch`) failed both tests with `Reason: cannot start ...: session process did not start` instead of the version reason. Probe: with other version replaced while a gated dev role ran (work mode), dev ended, the old engine processed its result, then wrote the version `Reason:` stop for lead, kept the session directory and left the run not ended; after restoring the program and `answer ID again`, the new engine started lead, closer and ended closed.
- Point 3 (missing / no version): read `process.rs:504-519`; both tests pass. Mutant M3 (drop the `NotFound` branch) failed `loop_engine_stops_when_program_is_missing` with `Reason: cannot start PATH: No such file or directory (os error 2)`; the no-version test still passed in that run. Probe with an empty executable file replaced by rename gives `Reason: cannot start PATH: Exec format error (os error 8)` and the engine stays alive (decision 5 start error, not a version-line result); not a finding.
- Point 4 (`Reason:` line before `Log:`): read all failed start stops in `driver.rs`: `failed_start_stop` at 1748-1768, the `process_completed` failed-start stop at 1038-1062 (default text), and the prepare/launch failure branches at 2255 and 2333; `gate_refused_stop`, rework and post-run failures are not "could not start". The two required tests pass; mutant M4 (ignore `take_start_reason` and use the default in the prepare failure branch) failed `loop_engine_failed_stop_names_a_start_failure_that_is_not_the_program`.
- Point 5 (running role and closer): both `takes_result` tests and both closer tests pass. Probe: a closer that ends after another version is put at the path writes `Not committed: blt-loop at PATH is version 0.0.0; this engine is version 1.5.7. Start the run again to use version 0.0.0.` in `result` (confirmed). Mutant M5 (skip `_commit`, write `Not committed: mutant lost commit`) failed all four point-5 tests because the run did not close. Mutant M5b (run `_commit` but overwrite `result` with `Not committed: fixed <status>`) survived both closer tests: see gate-2.
- Point 6 (manual `session start`): read `session_start` check at `src/loop/session.rs:1824` and `session_launch` check at 1612; test passes. Mutant M6 (remove the check in `session_launch`) failed `loop_session_start_refuses_when_program_has_another_version` with `blt-loop: session process did not start`. The test does not catch the missing check before `prepare_dev`: see gate-1.
- Point 7 (`current_exe` grep): `checked by a probe` — command output has only `src/loop/main.rs:108`.
- Point 8 (README and handoff text): read both as above; matches the required points.
- Point 9 (gates): commands above pass.

### Full-round probe categories

- files: missing, unreadable, not made by the tool, empty: `checked by a probe` — missing program is covered by `loop_engine_stops_when_program_is_missing`; no-version and foreign script (`echo hello`) by `loop_engine_stops_when_program_gives_no_version`; unreadable/non-executable copy (`chmod 644`) by the changed `loop_work_engine_saves_a_real_failed_launch_after_info` (`Reason: cannot start PATH: ...`); an empty executable file replaced by rename gave `Reason: cannot start PATH: Exec format error (os error 8)` and `failed` stop, engine still alive (decision 5).
- a tool or command failing in the middle of a change: all or nothing: `not used here, because` this change adds no multi-file write or install step; it reads the program at the start path and writes the existing stop/result files. The program failures above (missing, no version, non-executable, empty) and the `dev` preparation failure test cover the new failure paths.
- parallel work: other loops, other issues changing main: `not used here, because` the change touches no main branch or shared registry; each process stores its own start path and one issue's stop. A role running during the install in work and cruise is checked by the four `takes_result`/closer tests; probe with a gated dev role and other version confirmed the session directory and result stay.
- the repository: submodules, nested checkouts, renames, long histories: renames `checked by a probe` — every new install test replaces the program by rename and the same-version/other-version/missing/no-version scenarios pass; the probe that restores `current_exe()` reproduces the Linux failure after rename. Submodules, nested checkouts and long histories are `not used here, because` the change reads no Git history or worktree layout and starts the executable by its absolute start path in any directory (the tests use a copy in the scratch directory).
- the system: another OS, another git version, long paths, a file system that ignores letter case: `not used here, because` this host is Linux on a case-sensitive file system and only the Linux target was tested; the change uses no Git version-specific behavior and passes the start path verbatim to `Command`. macOS and Windows behaviour is from the handoff and platform notes, not run here.
- a run started again or stopped in the middle: `checked by a probe` — the other-version tests stop the old engine without an `end` file and with `state=ended` absent, then `answer ID again` starts a new engine that starts the role and closes the run; probe with a gated dev role confirmed the old engine retires after the role result, keeps the session directory, and the new engine goes on to lead, closer and closed.

### Mutants

Mutants ran only in the isolated copy `/config/workspace/Billet/tmp/b292-audit` (removed after), one product change at a time, each with only the test for that point.

- Point 1: M1 (invert `found == own` to `found != own` in `check_program`) failed `loop_engine_work_starts_next_role_after_install_of_same_version` (no launch pause, stop before role).
- Point 2: M2 (remove the second `program_changed` before launch after `pause_before_launch`) failed `loop_engine_work_stops_on_other_version_after_install` and `loop_engine_cruise_stops_on_other_version_after_install` (stop `Reason: cannot start ...` instead of version).
- Point 3: M3 (remove the `NotFound` arm in `check_program`) failed `loop_engine_stops_when_program_is_missing`; `loop_engine_stops_when_program_gives_no_version` passed.
- Point 4: M4 (replace the prepare-failure reason with `NO_START_REASON` always) failed `loop_engine_failed_stop_names_a_start_failure_that_is_not_the_program`; `loop_work_engine_saves_a_real_failed_launch_after_info` passed.
- Point 5: M5 (skip closer commit and write `Not committed: mutant lost commit`) failed all four point-5 tests; M5b (run commit but write `Not committed: fixed <status>`) survived both closer tests: see gate-2.
- Point 6: M6 (remove the check in `session_launch`) failed `loop_session_start_refuses_when_program_has_another_version` (`blt-loop: session process did not start`).
- Points without mutants: point 7 is a grep rule about code text; point 8 is README/handoff text; point 9 is the gate commands. No mutation needed for text, documents or configuration.

## Not verified

- Native macOS and Windows runs: only Linux was available; the new tests are `#[cfg(unix)]`, and macOS/Windows behaviour comes from the handoff and platform notes.
- The real skill install's directory rename gap: the tests replace `bin/loop` by a file rename, not `__skill install`'s rename of the skill directory to a backup and back. During that brief gap a check at the start path would see a missing program and make the `missing.` failed stop as the contract says; this was not reproduced.
- The `Reason:` line in the `process_completed` failed-start branch (`driver.rs:1038-1062`) has no test of its own; read only.
