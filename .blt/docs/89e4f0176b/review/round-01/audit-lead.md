# Audit: B236, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff 1a808a8f138d untracked e69de29bb2d1`. `main` moved to `5e3c1c22` during the audit; the B236 worktree did not change. `git diff --check` passed.

## Findings

### lead-1 (P1) A late read error loses an end that was not shown

- Kind: forced failure
- Where: `src/loop/cruise.rs:348-375`, `src/loop/engine.rs:1273-1288`.
- Problem: The live read saves the offset before it prints. If that read takes the end and the next read of `events` fails, the call leaves the end marker but keeps the new offset. The retry skips the end text and sends an end signal.
- Reproduce: In a test project, pause `navigate cruise` with wait `0` just before it takes events from a live run. End the run with `navigate cruise stop`. Let the reader take the events and pause it at its third lock of `cruise.events.guard`, before the strict end read. Move `events` away, resume the reader, then put `events` back. The probe saw exit `2` with the path, no output and no bell on failure. The offset already covered all 71 bytes. The retry exited `0` with only `Next: none` and one bell.
- Expected: The failed call must not mark any unseen part of the end as read. The retry shows `Run ended:` and its rows, then signals once and removes the run.

### lead-2 (P1) A cruise answer can start a later work driver

- Kind: normal use
- Where: `src/loop/answer.rs:308-328`; related test at `tests/cli.rs:23678`.
- Problem: Only the run ID is saved under the issue lock. Reading the run kind after the unlock can select the `work` branch for a new run of the same issue. The same race also changes the answer's `Next:` line.
- Reproduce: Pause an `answer ID again --reason retry` at `BLT_LOOP_TEST_ANSWER_DRIVER_GATE`. Stop and read the old cruise end. Approve the test issue and start `work ID` for that issue with `BLT_LOOP_INTERNAL=1` so its own driver does not start in the test. Resume the answer. The probe saw a new work `driver.pid` and `Next: blt-loop session wait ID`. A related test gap uses the same issue with a new cruise: moving the issue run ID read after the unlock starts the new driver, but the handoff test with two different issues still passes.
- Expected: The answer uses the kind and ID of the run it answered. It starts no driver after that cruise is gone, for either kind of replacement, and keeps the cruise `Next:` line.

### lead-3 (P1) An old driver can claim the issue of a new run

- Kind: forced failure
- Where: `src/loop/engine/driver.rs:1840-1865`, `src/loop/session.rs:1166-1218`, `src/loop/review_role.rs:769-836`.
- Problem: The driver drops the issue lock and runs developer preparation before it checks the run again. That preparation can make a worktree and claim the issue. The later check stops the role from starting, but does not stop the earlier writes.
- Reproduce: Use the test claim gate to pause the old driver's developer preparation at `blt claim`. Remove its cruise `driver.pid` to force driver recovery, stop and read the old end, then start a new cruise with the same issue and no driver. Check `blt show` before and after opening the claim gate. The probe saw `status: open` before, `status: claimed` after, and exit `0` from the old driver.
- Expected: Once the old run is gone, its driver and its preparation do not claim the issue, change its worktree, or start any role for the new run.

## Verified claims

- Point 1: `loop_cruise_old_answer_starts_no_new_driver` passed for another issue. The pause probe also passed for no run, a new cruise of the same issue, and a driver restart in the same run. The new work run of the same issue failed as `lead-2`.
- Point 2: `loop_cruise_two_fresh_starts_join_one_run` and `loop_cruise_old_driver_acts_only_on_its_own_run` passed. `src/loop/cruise.rs:1642-1667` holds the end lock across the check and publish, and `src/loop/cruise.rs:1365-1382` retries by the add path. The late claim case failed as `lead-3`.
- Point 3: `loop_cruise_failed_events_read_keeps_the_end` passed for missing and unreadable `events` when the run was already ended. A replacement-start probe also kept the old end on missing `events` or a directory in its place, then showed it on retry. An empty readable file was not a read error. The late failure lost the text as `lead-1`.
- Old code with the two test pauses: the answer, old-driver and failed-events tests failed at their target assertions; the two-fresh-start test passed. That part of point 2 was already on `main`. The tests use file gates, locks or child exit for order.
- Mutants in a copy: an answer reading the issue run ID after the unlock survived the handoff test and failed the same-issue cruise probe (`lead-2`). A driver loading the new run ID after its start pause, a second start refusing instead of adding, and a read error without a path were all caught by their handoff tests.
- Normal output: the full suite passed, including the cruise checks for start, add, answer, stop and end. The local test list has 90 `loop_cruise` tests, not the 89 from the handoff. `cargo fmt --all -- --check`, Clippy for Linux and Windows, and full tests on stable and Rust 1.89 passed. Both full test runs used clean target directories and had 14 library, 79 binary, 882 CLI and 23 prompt tests pass, with 1 CLI test ignored. The default target had a stale binary and failed 189 CLI tests; a clean build from the same source fixed that result. I did not change the default target.
- Files, missing, unreadable, not made by the tool, empty: checked by a probe or the permissions test above.
- A failed step in a change: checked by a probe (`lead-1` and replacement after a read error); the full suite also covered failed start and add writes.
- Parallel work: checked by a probe (two starts, replacement during an answer or driver, and readers of one end). Other issues changing `main` are not used here, because these run and queue locks do not use the branch tip.
- Repository shapes: submodules, nested checkouts, renames and long history are not used here, because the changed paths use the project root and run files after the project is found.
- System shapes: Linux and Git 2.43 ran the tests. Windows Clippy checked the build. Other Git versions, long paths and case-insensitive names are not used here, because the changed lock paths are fixed names under the resolved state path, not Git output or names that differ only by case.
- A run started again or stopped in the middle: checked by a probe (old run stops while an answer or driver waits, then it is replaced); `loop_cruise_end_retry_and_second_reader` also killed an end reader and checked retry.
- No new lock or state file in the diff. No contract notes.

## Not verified

- Runtime on macOS or Windows. The gate and lock probes ran on Linux.
- Whether `session wait` also loses a late end. It uses the same offset helper, but the failure probe used `navigate cruise`.
