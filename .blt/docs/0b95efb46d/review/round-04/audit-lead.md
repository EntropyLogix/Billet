# Audit: B228, round 04 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `ce893c41d7b1149b653b9559d1f1359c200cfb27`, diff `2a2660568301`, untracked `e69de29bb2d1`. I read `blt show B228`, the diff against the merge base, `feedback-3.md`, and the earlier decisions. No contract notes are open. Git status did not change in the audit worktree.

## Findings

### lead-1 (P1) A wait for an old issue takes the end of a new cruise

- Kind: normal use
- Where: `src/loop/engine.rs:1796-1824,1858-1870,1904-1909`; `src/loop/cruise.rs:188-195,700-705`.
- Problem: `session wait` gets the ID of the cruise in the project, not the run of the issue named on the command line. The end lock checks that ID, so it lets a new call for an old issue print and remove the end of a different run. The new run loses its end signal.
- Reproduce: In a scratch project, set `signal` to `bell` and add two proposed issues, B1 and B2. Run `navigate cruise B1`, `navigate cruise stop`, and `navigate cruise` to read the first end. Run `navigate cruise B2` and `navigate cruise stop`. Now run `session wait B1 --timeout 1`. It exits 0, prints the B2 stop and end, gives no bell, and removes the new run. A following `navigate cruise` exits 2 with usage instead of ringing for the B2 end. No file fault, test hook, or overlap is needed.
- Expected: A wait for B1 cannot read or remove B2's end. The next `navigate cruise` reports B2's end and rings once for it.

### lead-2 (P1) An end read drops its report when the events file cannot be read

- Kind: forced failure
- Where: `src/loop/engine.rs:1143-1149,1173-1182`.
- Problem: A missing or unreadable `events` file is treated as empty. The reader prints no end report but rings, exits 0 and removes the run.
- Reproduce: Start and stop a cruise, then move `events` out of its run directory, or set its mode to `000` as a non-root user. In both cases `navigate cruise` prints just `Next: none`, gives one bell and removes the `end` file. A retry cannot read the report after the fault is removed.
- Expected: Report the read failure, keep the run and allow a retry. Do not signal an end that was not reported.

### lead-3 (P2) The retry test does not check the order of output and offset writes

- Kind: forced failure
- Where: `tests/cli.rs:23082-23106`; `src/loop/engine.rs:1173-1178`.
- Problem: The test checks the first exit code and the retry, not whether output came before the failed offset write. It also does not test a failure to write the output.
- Reproduce: In a scratch copy, move the offset write before the stdout block. `loop_cruise_end_retry_and_second_reader` still passes. The real code keeps the end on a write to `/dev/full`; that case is not in the test.
- Expected: A test fails if the end offset is written before the output is flushed.

## Verified claims

- Point 1: `loop_engine_work_signals_a_new_stop_once`, `loop_engine_cruise_signals_a_new_stop_and_the_end`, and `loop_engine_cruise_session_wait_signals_a_new_stop_once` check the stop and bell, plus the desktop message with `all`. The tests for two stops, a close with more work, a wait, a stop replay at the end, and stops across readers pass (`tests/cli.rs:14570,22754,22786,22839,22894`). The four checks of normal use from round 01 pass; its forced signal state write failure test also keeps the stop and `Next:` (`tests/cli.rs:22940`).
- Round 02 D1 and round 03 D1: The pause test at `tests/cli.rs:22998` passes for both kinds of reader. A reader that has already read the old ID leaves a new ended run in place. A new call for an old issue is not covered by that test; see lead-1.
- Round 02 D2: `loop_cruise_restart_collects_new_stops_in_one_signal` checks two stop blocks and the old end, with two bells total (`tests/cli.rs:23231`). It passes.
- Round 03 D2: The offset write fault, the killed reader and the second reader in `tests/cli.rs:23075` all pass. The shared lock and ID check are at `src/loop/engine.rs:1124-1183`; a new start holds the same lock until settings are saved (`src/loop/cruise.rs:682-726`). Both readers use the same end helpers. The old rename claim is gone.
- Points 2 and 3: `loop_session_wait_signals_follow_the_signal_setting` checks the five config lines and the bell and desktop output by hand. `loop_engine_wrong_signal_counts_as_off_and_does_not_stop_the_run` checks the wrong-value line and a cruise reaching its stop without a signal (`tests/cli.rs:22469,22668`).
- Point 4: `loop/roles/config.md:120-122` asks one question with three choices. `loop/README.md:498-519` gives the choices, the default and the times a signal comes. No mutant for these text checks.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --offline --locked --all-targets --quiet -- -D warnings`, the same Clippy check for `x86_64-pc-windows-msvc`, `cargo test --offline --locked --quiet`, `cargo +1.89 test --offline --locked --quiet` and `git diff --check` pass. The full suites ran the named handoff tests.
- Point 1 mutants: The tests catch a work wait without its bell, a replay counted as new, and a missing cruise end signal. The old ID test catches removal of the run ID comparison. The offset order mutant survives; see lead-3.
- Points 2 and 3 mutants: The tests catch a bell with no setting and a wrong-value line that omits the valid choices.
- Files (missing, unreadable, not made by the tool, empty): checked by a probe. A missing loop file or a directory at its path shows off (not set). An unreadable or empty file shows off (the loop file is not valid). A file written by hand with `null` or an object for `signal` lists the wrong value and all three choices. Missing and unreadable end events show lead-2.
- A tool or command failing in the middle: checked by a probe. An ended-run read with stdout set to `/dev/full` exits 2, leaves the end in place, and the next normal read prints it and rings once. See lead-2 for a failed event read.
- Parallel work: checked by a probe. When one `navigate cruise` and one `session wait` for that run read one end, only the first prints the end. It rings if the first was `navigate cruise`; the other prints `Next: none` and is silent. A change to `main` by another issue is not used here, because the end reader checks local run state, not the branch.
- Repository: checked by a probe. Two nested checkouts share a state root but have separate runs. Both end reads print the report and ring once. Submodules, renames and long history are not used here, because the change does not read submodules, names from old trees or history.
- System: checked by a probe. The nested checkout paths are 235 and 333 bytes on Linux with Git 2.43.0. See Not verified for other systems.
- A run started again or stopped in the middle: checked by a probe. Start and stop the next run after reading the first end; the wait for the old issue shows lead-1. End retry after a killed reader is also checked in `loop_cruise_end_retry_and_second_reader`.

## Not verified

- Native Windows and macOS locks and notifications, a file system that ignores case, and a second Git version need runs on those systems. Windows Clippy checks the code, not its behavior there.
