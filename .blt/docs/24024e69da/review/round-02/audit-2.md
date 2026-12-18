# Audit: B199, round 02 (2)

## Verdict

accepted

## Code state

matches the handoff (HEAD 991c46e1013b737bc83d3f97edfc5c36cacf2e13 diff f93849d7dad6 untracked e69de29bb2d1).
The worktree is `/config/workspace/Billet-b199`. The diff from the base
(`991c46e`) changes `src/loop/cruise.rs`, `src/loop/engine.rs`,
`src/loop/engine/driver.rs` and `tests/cli.rs`. No other auditor report
exists. This report is the only report.

## Findings

None.

## Verified claims

- Previous decision D1 (P1, lead-1): `src/loop/engine/driver.rs:108-117`
  exits the work driver when `issue_terminal` is true and `run_kind()` is
  not `work`, before and after `drive_issue`. The test
  `loop_engine_work_driver_leaves_a_cruise_run` (`tests/cli.rs:58973`)
  passes. It checks that the work driver is gone before the cruise run
  ends, the output has `Run ended: 1 issue: 1 closed, 0 stopped` and ends
  with `Next: none\n`, there is no work `end` or `events` file, the run
  file has `state=closed`, the work pid is gone and the issue is closed.
  Mutant: replace both `if self.issue_terminal(&state) && state.run_kind() != "work"`
  guards in `tick_work` with `if false`; the test failed (exit 101, took
  121 s) at `tests/cli.rs:13143`, `work driver of a cruise run survived`.
- Previous decision D2 (P2, lead-2): in
  `src/loop/engine/driver.rs:294`, changing `Mode::Work => "cruise"` to
  `Mode::Work => "one"` fails
  `cargo test --locked --test cli loop_engine_work_driver_leaves_a_cruise_run --quiet`
  (exit 101, 20 of 20 failed). The unchanged code passes.
- Previous decision D3 (P3, lead-3): the test
  `loop_engine_cruise_driver_drives_run_without_kind` (`tests/cli.rs:59035`)
  passes. It starts a cruise run, adds the issue `B2` with a run file that
  has no `kind`, and checks that cruise starts dev for `B2`, closes it and
  prints `Run ended: 2 issues: 2 closed, 0 stopped`. Mutant: replace
  `issue::value(&state.run_file, "kind").as_deref() == Some(other_mode)`
  at `src/loop/engine/driver.rs:297` with `state.run_kind() == other_mode`;
  the test failed (exit 101) at `tests/cli.rs:59070` with
  `Run ended: 1 issue: 1 closed, 0 stopped` and no role for `B2`. The
  unchanged code passes.
- Round 01 changes stay in the tree: `settled_stop`
  (`src/loop/engine.rs:296`) is called by `wait_work` (`engine.rs:1232`),
  `wait_cruise_issue` (`engine.rs:1347`) and `wait_cruise`
  (`src/loop/cruise.rs:291`). The waits use `wait_until`, `work_wait_until`,
  `cruise_wait_until`, `CRUISE_GATE` or `LONG_WAIT`; the remaining short
  waits in `loop_engine_` tests are retry loops or calls whose state is
  already set.
- 200 runs on a busy machine: direct test binary runs, 40 test processes
  at a time, all exit code 0:
  - `loop_engine_work_driver_leaves_a_cruise_run`: 200 of 200.
  - `loop_engine_cruise_driver_drives_run_without_kind`: 200 of 200.
  - `loop_engine_repeated_stop_block_appended_and_printed_once`: 200 of 200.
  - `loop_engine_session_wait_takes_the_stop_block_that_is_being_written`:
    200 of 200.
- Contract: product changes. Round 02 changes only `tick_work` in
  `src/loop/engine/driver.rs`; the handoff Changes section gives what and
  why (D1). Round 01 product changes are listed in the round 01 handoff.
- Gates, run by me in `/config/workspace/Billet-b199`:
  - `cargo fmt --all -- --check`: exit 0.
  - `cargo clippy --quiet --locked --all-targets -- -D warnings`: exit 0.
  - `cargo test --locked --quiet`: exit 0 (`cli`: 742 passed, 1 ignored;
    library: 63 passed; other: 14 and 23 passed).
  - `cargo +1.89 test --locked --quiet`: exit 0 (same counts).
- `Contract notes`: the role header has no `Contract notes:` IDs; the
  handoff says "None in the header." No ID is missing or not done.
- Basic English: the round 02 handoff is clear and short. The diff adds no
  code comments.
- Points with mutants: D1 (`tick_work` guard dropped), D2
  (`Mode::Work => "one"`), D3 (`state.run_kind() == other_mode`). All three
  mutants fail the new tests as shown above.
- Points without mutants: the 200-run stability point is about test waits
  and load, checked by the four 200-run batches and both full suites. "No
  product change unless the cause is in product" is a handoff text point.
  The round 01 stop block behavior is unchanged by round 02; its mutants
  were in round 01 and the tests pass in the full suites.

## Not verified

- I did not repeat the full round 01 matrix (58 tests, 200 runs each, with
  4 full `cli` suites in a loop). Round 02 reports only the two new tests
  200 times each; I repeated those and two stop block tests 200 times at
  40 at a time, and ran both full suites.
- I ran only Linux (x86_64, Rust 1.100 and 1.89). Other systems were not
  run.
