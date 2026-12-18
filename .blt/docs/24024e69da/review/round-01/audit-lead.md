# Audit: B199, round 01 (lead)

## Verdict

changes needed

## Code state

matches the handoff (HEAD 991c46e1013b737bc83d3f97edfc5c36cacf2e13
diff 2edff4886c07 untracked e69de29bb2d1).
The changes are in `src/loop/engine.rs`, `src/loop/cruise.rs`,
`src/loop/engine/driver.rs` and `tests/cli.rs`. The worktree is
`/config/workspace/Billet-b199`.
No other auditor report exists. This report is the only report.

## Findings

### lead-1 (P1) Work driver changes a cruise run after the cruise run takes the issue

- Kind: normal use
- Where: `src/loop/engine/driver.rs:104` (`tick_work`) and
  `src/loop/engine/driver.rs:286` (`issue_terminal`)
- Problem: A work driver that sees `kind=cruise` in the run file stops
  driving the issue, but `tick_work` ends the work driver only on
  `closed`, `stopped` or `ended`. During the cruise run the work driver
  stays alive. When the cruise run writes `state=closed`, the work driver
  writes the work `end` file, adds `Run ended` to `state/events`, and
  changes the run file to `state=ended`. The cruise `finish_cruise` then
  reads `state=ended`, so its `end_events` counts no closed issue. The
  output is `Run ended: 0 issues: 0 closed, 0 stopped`, and the run file
  stays `state=ended`.
- Reproduce: In a temporary copy, add a probe test with the existing
  helpers `install_claim_wait` and `BLT_TEST_CLAIM_WAIT`:
  create an open issue with `cruise_prepare`; run `work ID` with
  `BLT_TEST_CLAIM_WAIT=1`; wait for `claim-wait-started`; run
  `session stop ID`; run `navigate cruise ID` with `CRUISE_GATE=dev` and
  `BLT_LOOP_WAIT=0`; write `claim-wait-release`; wait for the dev session
  start. The work engine process is still in `/proc`. Run `open_gate` and
  `cruise_finish` until `Next: none`. The output has
  `Run ended: 0 issues: 0 closed, 0 stopped`, and `run` ends with
  `state=ended`.
- Expected: The work driver exits when another mode owns the issue and
  writes no state or events for that issue. The output has
  `Run ended: 1 issue: 1 closed, 0 stopped`, and `run` keeps
  `state=closed`.

### lead-2 (P2) No test covers the work driver meeting a cruise run

- Kind: normal use
- Where: `src/loop/engine/driver.rs:288` and `tests/cli.rs:58932`
- Problem: The new test
  `loop_engine_cruise_driver_starts_no_role_of_a_work_run` covers only
  `Mode::Cruise => "work"`. A mutant that changes `Mode::Work => "cruise"`
  to `Mode::Work => "one"` passes all 65 `loop_engine_` tests. The work
  half of the cross-mode guard is untested. lead-1 shows that this path
  has a bug.
- Reproduce: In a temporary copy, change `Mode::Work => "cruise"` to
  `Mode::Work => "one"` in `issue_terminal`. Run
  `cargo test --locked --test cli loop_engine_ --quiet`: 65 passed.
- Expected: A test where a work driver meets a cruise run fails on this
  mutant.

### lead-3 (P3) No test covers an incomplete run file in `issue_terminal`

- Kind: normal use
- Where: `src/loop/engine/driver.rs:291`
- Problem: The handoff says "Only a written `kind` counts, so an
  incomplete run file does not end a run." No test fails if this check
  uses `state.run_kind() == other_mode`, which defaults a missing `kind`
  to `work`. With that mutant all 65 `loop_engine_` tests pass, but a
  cruise driver treats an incomplete run file as a work run and skips
  the issue.
- Reproduce: In a temporary copy, replace the
  `issue::value(&state.run_file, "kind").as_deref() == Some(other_mode)`
  expression with `state.run_kind() == other_mode`. Run
  `cargo test --locked --test cli loop_engine_ --quiet`: 65 passed.
- Expected: A test with a run file that has no `kind` fails on this
  mutant.

## Verified claims

- Contract notes: the header has no `Contract notes:` IDs. The handoff
  says "None in the header." No ID is missing or not done.
- Cause is in the product: I read `src/loop/engine.rs`,
  `src/loop/cruise.rs` and `src/loop/engine/driver.rs`. In a temporary
  copy I restored the HEAD product code and kept the new tests.
  `loop_engine_session_wait_takes_the_stop_block_that_is_being_written`
  failed at `tests/cli.rs:58700` (the third wait showed the old stop
  block after the stop file was gone). The claim is confirmed.
- Stop block fix: `settled_stop` (`src/loop/engine.rs:296`) takes the
  issue lock after it sees a stop file, then reads the stop again.
  `wait_work`, `wait_cruise_issue` and `wait_cruise` call it before they
  show a stop block. The new test passes. In the same HEAD product copy,
  the new test failed as the handoff says.
- Driver other-mode fix: `issue_terminal` checks the written `kind`
  against the other mode. The new test passes, and fails on HEAD product
  code at `tests/cli.rs:58962` with dev sessions for B1, B2 and B3. The
  work direction has the gap in lead-1 and lead-2.
- Other fixed tests: I read the `tests/cli.rs` diff. The changed waits
  use `CRUISE_GATE`, `wait_until`, `work_wait_until`, `cruise_wait_until`
  or `LONG_WAIT`. Remaining 1 second waits in `loop_engine_` tests are
  retry loops or check command output already in the same call. The full
  `cli` suite passes on stable and 1.89 (see below). The target test
  failed 0 of 200 parallel runs at 40 at a time.
- Old product with new tests: confirmed both new tests fail on HEAD
  product code, as the handoff says.
- Gates:
  - `cargo fmt --all -- --check`: exit 0.
  - `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
  - `cargo test --locked`: exit 0 (`cli`: 740 passed, 1 ignored;
    library: 63 passed; other: 23 passed).
  - `cargo +1.89 test --locked`: exit 0 (same counts).
- Files, first round: checked by probes. Existing
  `loop_engine_invalid_stop_file_is_treated_as_missing` covers an empty
  stop file; `loop_engine_shorter_events_file_reads_from_start` covers
  missing or shorter events; the new stop test removes the stop file and
  checks no stop is shown; `read_stop` treats unreadable or invalid
  files as missing. No new file format or writer is added.
- A tool or command failing in the middle, first round: checked by
  probes. The full suite includes tests that kill a driver between the
  stop write and the event write
  (`loop_engine_cruise_prints_stop_block_when_event_is_lost`,
  `loop_engine_cruise_stop_block_between_append_and_marker_prints_once`).
  The change adds no multi-file command.
- Parallel work, first round: checked by probes. The new driver test,
  the parallel loop tests and 200 parallel runs of the target test at 40
  at a time pass. Other issues changing `main` is not used here, because
  this change does not touch git or `main`.
- Repository, first round: not used here, because the change does not
  touch submodules, nested checkouts, renames, git history or issue
  storage paths. It changes loop state files and tests only.
- System, first round: not used here, because the change adds no OS,
  git-version, long-path or case-insensitive file system logic. It uses
  the existing `std` file locks and paths.
- A run started again or stopped in the middle, first round: checked by
  tests in the full suite and probes:
  `loop_engine_restart_takes_over_running_session`,
  `loop_engine_session_stop_removes_cruise_queue_id`,
  `loop_engine_cruise_stop_while_role_starts_starts_no_session`,
  `loop_engine_work_stop_while_role_starts_starts_no_session`,
  `loop_engine_session_wait_takes_the_stop_block_that_is_being_written`,
  and the lead-1 probe.
- Mutants:
  - Stop block printed once: mutant in `src/loop/engine.rs:1268` (render
    the block even when `saw_stop` is true) failed
    `loop_engine_repeated_stop_block_appended_and_printed_once`
    (`left: 2`, `right: 1`). Caught.
  - Answered stop not shown again: mutant in `src/loop/cruise.rs:309`
    (drop `stop_block_announced`) failed
    `loop_engine_repeated_stop_block_appended_and_printed_once`
    (`left: 1`, `right: 0`). Caught.
  - Cruise driver leaves a work run: mutant in
    `src/loop/engine/driver.rs:289` (`Mode::Cruise => "one"`) failed
    `loop_engine_cruise_driver_starts_no_role_of_a_work_run`. Caught.
  - Work driver leaves a cruise run: mutant in
    `src/loop/engine/driver.rs:288` (`Mode::Work => "one"`) passed all
    65 `loop_engine_` tests. Not caught: lead-2.
  - Only a written `kind` counts: mutant in
    `src/loop/engine/driver.rs:291` (`state.run_kind() == other_mode`)
    passed all 65 `loop_engine_` tests. Not caught: lead-3.
  - Points without mutants: the 200-run stability point is about test
    waits and timeouts, not a product code branch; it was checked by the
    full suites and the 200 parallel target runs. "No product behavior
    change unless the cause is there" is a handoff text point.

## Not verified

- The full 58-test, 200-run load matrix from the handoff was not repeated
  here. I ran the target test 200 times at 40 at a time, and both full
  suites. To confirm the matrix, run the 58 tests 200 times with 4 full
  `cli` suites in a loop as in the handoff.
