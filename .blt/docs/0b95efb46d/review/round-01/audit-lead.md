# Audit: B228, round 01 (lead)

## Verdict

changes needed

## Code state

The code matches the handoff: `HEAD ce893c41d7b1149b653b9559d1f1359c200cfb27 diff dd7abd5eca25 untracked e69de29bb2d1`. Reviewed the full change from the branch base. `git diff --check` passed; `git status --short` showed the same 12 changed files after the probes.

## Findings

### lead-1 (P1) Issue wait gets the stop signal wrong for stops of other issues

- Kind: normal use
- Where: `src/loop/engine.rs:1595-1601,1687-1707`
- Problem: the issue wait reads the shared event log with its own offset. It uses the shown state of only the issue it waits for to decide if the whole batch is new. Cases: a stop of another issue rings again; a new stop of another issue is silent when the batch also has an old stop of the issue being waited for.
- Reproduce: in the scratch probe `b228_audit_cruise_cross_reader`, set `signal` to `bell`, then start `navigate cruise B2 B1 --parallel 2`. B1 is proposed; B2 has a prepared dev held at a gate and set to ask a question on release. Cruise prints the B1 stop and rings once. `session wait B2 --timeout 1` prints the same B1 stop and rings again. Release B2's dev, wait for its question stop in the event log, and run `session wait B1 --timeout 1`. It prints the old B1 stop and the new B2 stop but does not ring. Both waits exit 0.
- Expected: no signal in the first issue wait, and one in the second. The signal follows the stops in the output, not which issue the command waits for.

### lead-2 (P1) The final cruise read signals again for an old stop

- Kind: normal use
- Where: `src/loop/cruise.rs:403-416`
- Problem: the final read treats every `Stop:` line left for the cruise reader as new, even if an issue wait has already shown it.
- Reproduce: continue `b228_audit_cruise_cross_reader` after `session wait B1` has shown the B2 question stop. Run `navigate cruise stop`, then `navigate cruise`. It prints that B2 stop again, `Run ended: 2 issues: 0 closed, 2 stopped` and `Next: none`. Stderr has `[7, 7]`.
- Expected: only the end signal for this final read. If there truly is a new stop, the end signal must still be given.

### lead-3 (P1) A failed signal state write hides the stop even with signals off

- Kind: forced failure
- Where: `src/loop/engine.rs:553-560,1504-1506,1554-1580`
- Problem: the wait takes the events and advances the offset before it writes the new `stop-shown` file. If that write fails, the command exits before it prints the stop or `Next:`. The write also happens with the default `off` mode.
- Reproduce: in `b228_audit_marker_io_failure`, start `work` on a proposed issue with no `signal` key. Make `stop-shown.loop-tmp` a directory in that issue's scratch state directory. Run `session wait ID --timeout 120`: exit 2, empty stdout and stderr, and `events.offset` advances to 258. Remove the directory and wait again: exit 0 and the active stop is printed.
- Expected: a signal state write failure must not take the event batch without reporting it. The stop and its `Next:` must be available to the person even if signal state cannot be saved.

### lead-4 (P2) No test fails when a cruise close rings while work remains

- Kind: normal use
- Where: `tests/cli.rs:14570-14602,22737-22764`
- Problem: the waiting test checks for silence but does not show a close. The test that shows a close before the end does not turn on signals or check stderr.
- Reproduce: in the scratch copy, add a signal in `wait_cruise` for a close with no new stop and no end. Both `loop_engine_cruise_waiting_does_not_signal` and `loop_cruise_wait_stops_at_a_close_while_another_issue_runs` pass.
- Expected: a test with signals on checks that a close while another issue is running gives no signal.

### lead-5 (P2) No test fails when a cruise call signals twice for two new stops

- Kind: normal use
- Where: `tests/cli.rs:22592-22646,60913-60996`
- Problem: the signal test shows just one stop per call. The parallel cruise test does not check the number of signals when a call shows more than one new stop.
- Reproduce: in the scratch copy, add a second signal when `stop_lines > 1` in `wait_cruise`. Both `loop_engine_cruise_signals_a_new_stop_and_the_end` and `loop_engine_cruise_parallel_and_stop` pass.
- Expected: a test shows two new stop blocks in one call with signals on and checks for one signal.

## Verified claims

- Contract point 1: `cargo test --offline --locked --quiet` passed the named work, cruise, cruise issue wait and waiting signal tests. Read the bell and notification assertions in `tests/cli.rs:22565-22585,22604-22645,22710-22730,22747-22762`. The final read after a stopped run signaled for the end, and a further read did not ring. See `lead-1` and `lead-2` for failures across readers.
- Contract points 2 and 3: `tests/cli.rs:22452-22546,22651-22685,27586-27632` and `src/loop/config.rs:1338-1354` passed. They check manual wait with no key, `off`, `bell`, `all` and a wrong string, show the wrong string and valid choices, and let cruise run with the wrong string. A separate `config --show` probe named a wrong value of `3`, listed all valid values and showed `Problems: none`.
- Contract point 4: `loop/roles/config.md:120-124` asks one signal question and does not change other keys. `loop/README.md:498-519` gives the choices, when signals come, and how to turn them on. `loop_role_texts_name_stats_and_quality_notes` passed.
- README gates passed: `cargo fmt --all -- --check`, `cargo clippy --offline --locked --all-targets --quiet -- -D warnings`, `cargo test --offline --locked --quiet`, and `cargo +1.89 test --offline --locked --quiet`. Stable: 928 passed, one ignored. No contract notes to check.
- Files (missing, unreadable, not made by the tool, empty): checked by a probe. An isolated loop file was missing, hand-written with `bell`, unreadable, and empty. `config --show` gave `off (not set)`, `bell`, `off (the loop file is not valid)`, and `off (the loop file is not valid)`, in that order.
- Failure in the middle of a change: checked by a probe. The new marker write can fail after the event offset advances; see `lead-3`.
- Parallel work: checked by a probe with two issues and different cruise readers; see `lead-1`. Other loops use other state directories. A move of `main` is not used by this path: the audit diff used the merge base and neither wait command changes `main`.
- Submodules, nested checkouts, renames and long history: not used here, because the new paths read the loop file and run state, not Git history or layout.
- Other OS, other Git version, long paths and case-insensitive file systems: not used in the Linux probes. This path does not call Git for its signal, uses fixed state file names, and keeps the existing platform notification tools. Native notification delivery was not tested.
- A run started again or stopped in the middle: checked by a probe. Wait again on the same stop, wait again after clearing the marker failure, stop a live cruise, read its end, then read again.
- Mutants caught: suppress the new stop signal in work, cruise, and cruise issue wait; forget shown state; suppress the cruise end signal; change `all`, `bell`, `off` or the missing-key result; turn on a wrong value; reject the key in validation; ignore the setting in manual wait. Only the tests for each point were run on each mutant.
- Mutants that lived: ring on a close while there is no end (`lead-4`); add a signal when one call shows two stops (`lead-5`). No mutants for the README, configurator text or the text of `config --show`; those were read and checked by tests or the config probe.

## Not verified

- No run on Windows or macOS. The Linux signal tests use a stand-in notification tool; they do not check the desktop itself.
