# Audit: B228, round 07 (lead)

## Verdict

accepted

## Code state

Matches the handoff: HEAD `ce893c41d7b1149b653b9559d1f1359c200cfb27`, diff `d92ffa53cde1`, untracked `e69de29bb2d1`. I read the diff from the merge base, the contract, the round 06 decision, and `feedback-6.md`. There are no contract notes to check. Git status in the issue worktree did not change.

## Findings

No finding needs rework in round 07. The two findings below are proposals under `feedback-6.md`.

### lead-1 (P1) Proposal: a cruise end is lost when events cannot be read

- Kind: forced failure
- Where: `src/loop/engine.rs:1220-1224,1255-1257`.
- Problem: A failed event read counts as an empty file. The reader rings and removes the run without showing the report. This is round 06 lead-3, not a change in round 07.
- Reproduce: End a cruise. Move `events` away or make it unreadable, then run `navigate cruise` with `"signal": "bell"`. In both cases the command exited 0, printed only `Next: none`, rang once, and removed the run.
- Expected: Show the read error, keep the end for retry, and do not signal for an end that was not shown.

### lead-2 (P1) Proposal: two fresh starts can replace a live cruise

- Kind: normal use
- Where: `src/loop/cruise.rs:506,720-738`; `src/loop/engine/driver.rs:75-85,155-163`.
- Problem: Both starts can choose to make a fresh run before either writes its settings. The second start can then replace the live queue. A driver that already wrote its PID for the first run can act on the replacement. The merge base also checks for a live run before writing the queue and reads the queue on each driver tick. This case does not require an old reader or an end.
- Reproduce: With no cruise, pause a start for B2 on the project config read, after it chose the fresh run path. Start B1 and pause its driver on the settings read just after it writes `driver.pid`. Resume the B2 start with `BLT_LOOP_INTERNAL=1`, then resume the B1 driver. In the probe the queue held only B2 and the B1 driver made B2's stop, even though B2 had not started a driver.
- Expected: A second fresh start must not replace a live run; a registered driver must not act on another run.

## Verified claims

- Round 06 D1: `loop_cruise_old_driver_start_leaves_a_new_run` (`tests/cli.rs:23437-23499`) pauses the attach at `driver.lock` and checks exit 0, `Next: none`, no bell, and no PID or lock for the new run. I also paused attach, start, stop and issue wait after the last parent check (`src/loop/engine.rs:1533-1546`). In each case I read the old end, started a new run with no driver, then let the caller spawn its child. Each caller exited 0 and printed `Next: none` with no bell; start and stop kept their own prefix. The new run got no PID, driver lock or events. The child checks the same run ID under the end lock before it writes the PID (`src/loop/engine/driver.rs:69-84`).
- Round 06 D1, live run: `loop_engine_cruise_session_wait_signals_a_new_stop_once` starts with no driver and checks that `session wait` starts one that makes a stop. `loop_cruise_old_end_reader_keeps_a_new_run`, `loop_session_wait_keeps_its_own_cruise_run`, and `loop_old_live_reader_keeps_a_new_cruise_run` check that old readers do not take a new run's events or end. All passed.
- Round 06 D2: `loop_cruise_stop_overlap_keeps_both_removals` (`tests/cli.rs:23504-23562`) blocks the second stop at the first stop's final queue lock, then checks both exits and the exact queue `B3`. The same queue lock is held through the read and write (`src/loop/cruise.rs:973-983`, `src/loop/engine.rs:1718-1730`). The test passed.
- Point 1: `loop_engine_work_signals_a_new_stop_once`, `loop_engine_cruise_signals_a_new_stop_and_the_end`, and the cruise issue wait test check the bell and desktop note for new stops, no signal on repeat, and a separate cruise end signal. The suite also checks two stops in one call, replay across readers and at the end, no signal for a close while work remains or for waiting, and a failed write of the shown state (`tests/cli.rs:14570,22754,22786,22839,22894,22940,23387`).
- Points 2 and 3: The by-hand test (`tests/cli.rs:22469-22565`) checks all values, no key, a wrong value, the `Signal:` line, and when the bell and desktop note come. The wrong-value cruise test (`tests/cli.rs:22668-22704`) reaches the stop without a signal or a config error. Both passed.
- Point 4: The configurator asks one question and names the three values (`loop/roles/config.md:120-122`). The README says how to turn the signal on and when it comes (`loop/README.md:498-519`). `loop_role_texts_name_stats_and_quality_notes` passed. No mutant for text.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --offline --locked --all-targets --quiet -- -D warnings`, the same Clippy check with `--target x86_64-pc-windows-msvc`, `cargo test --offline --locked --quiet`, `cargo +1.89 test --offline --locked --quiet`, and `git diff --check` all exited 0. Each suite had 939 passes and one ignored test.
- Mutants: Each change was made alone in a copy and failed its named CLI test at an assertion, not at build time. Point 1: no work stop signal, no cruise stop signal, no cruise end signal, and no check for a shown stop. Point 2: bell with no key and a by-hand wait that ignores the setting. Point 3: wrong value missing the list of valid values and a bell on a wrong value. D1: start uses the current run ID instead of the caller's ID; the test found a PID in the new run. D2: take the queue lock again after the read; the test found `B2` back in the queue. No mutant passed.
- Files (missing, unreadable, not made by the tool, empty): checked by a probe. A missing loop file showed off (not set); an empty or unreadable one showed off (the file is not valid). A hand-written `null` and an object showed the wrong value and listed `all`, `bell` and `off`. Missing and unreadable events gave lead-1.
- A tool or command failing in the middle: checked by a probe. An end read with stdout set to `/dev/full` exited 2 with no bell and kept the end. A retry printed the report and rang once. The suite also checks a killed end reader and a failed offset write (`tests/cli.rs:23231`).
- Parallel work: checked by a probe. The old driver starts and the new run overlap in D1, and two stops overlap in D2. Two fresh starts give lead-2. Other issues changing `main` are not used here, because the changed paths use run state, not branch history.
- Repository: checked by a probe. Two nested checkouts using one state home each printed their own end report and rang once. Submodules, renames and long histories are not used here, because the changed paths do not read Git trees or history.
- System: checked by a probe on Linux with Git 2.43.0 and checkout paths of 186 and 315 bytes.
- A run started again or stopped in the middle: checked by a probe. A stopped cruise was ended and replaced before an old caller tried to start its driver; see D1. The `/dev/full` retry also checked a run left after an output fault.

## Not verified

- Native Windows and macOS, a file system that ignores case, and another Git version were not run. Windows Clippy passed.
