# Audit: B278, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B278`: `Code: matches the handoff (HEAD e5f6f502eaedd8825f9005f1cf57278662be4a50 diff c46255fd15ef untracked e69de29bb2d1)`. `git status --short` in the worktree: only `M tests/cli.rs`. Base `e5f6f50`; `main` is now `61b2c69`. The diff applies to `main`'s `tests/cli.rs` with offsets only (`patch -p1 --dry-run`), and the 25 lines added on `main` have no new `navigate cruise stop`, `waits for the close of` or `engine_start_saved` forms.

## Findings

### lead-1 (P2) The tolerant stop helper is used where the run cannot end by itself, so a wrong `no cruise run is running.` refusal is no longer caught

- Kind: forced failure
- Where: `tests/cli.rs:14398` (`cruise_stop_or_ended`) and its 103 call sites, for example `tests/cli.rs:16514`, `26228` (`ended_cruise_without_stop`), `27719` (`late_failed_events_read_keeps_the_end`), `84943` (`loop_cruise_wait_returns_end_without_closed_after_the_run_is_stopped`), `72890` (`loop_engine_stop_removes_id_and_modes_refuse_live_runs`), `78037` (`loop_cruise_stop_race_adds_live_issue`), `26967`/`27256`/`27317` (old answer and old driver tests).
- Problem: the contract asks for the change of test 2 in "other tests with the same forms". In the old file the only guarded stop (`if !rest.ends_with("Next: none\n")` before `navigate cruise stop`) is test 2 (`old tests/cli.rs:16900`). The handoff puts the helper at every cleanup stop. The helper takes exit code 2 with `no cruise run is running.` as a pass, with no check that the run really ended. At places where a gate (`CRUISE_GATE`, `BLT_LOOP_TEST_END_GATE`), a sleep or a waiting session holds the run, or where the test is about the stop, this hides a product fault. One case group (same cause, same path): the strict stop form changed to the helper where the run cannot end by itself. Cases: the 13 peak-hours tests other than test 2, the session-limit and engine tests, the `loop_cruise_*` change/add/profile tests, the wait/wake tests, and the stop tests named above.
- Reproduce: in a copy, mutant in `src/loop/cruise.rs:2615`: `if !paths.settings.is_file() || paths.end.is_file() || ids.is_empty() {` (a stop with no ID always refuses with `no cruise run is running.`). Run the 89 tests that call `cruise_stop_or_ended` or `ended_cruise_without_stop` with `--exact`. New file: `test result: ok. 91 passed; 0 failed`. Old file (`git show HEAD:tests/cli.rs`): `test result: FAILED. 3 passed; 88 failed`; the 3 that pass are test 2 and the two `stop ID` tests of lead-2.
- Expected: every place where the run cannot end by itself before the stop keeps the strict form: the stop must succeed (and where the old code checked it, its output ends with `Next: none\n`). A refusal is a pass only where the run can end by itself (test 2, and other places where the test flow shows it). There, the refusal is a pass only when the run really ended. The mutant above must make the strict tests fail again, as the old file did.

### lead-2 (P3) Two cleanup stops of one issue became stops of the whole run

- Kind: normal use
- Where: `tests/cli.rs:73548` (`loop_engine_auditors_stop_for_review_without_full_note`), `tests/cli.rs:74101` (`loop_engine_invalid_stop_file_is_treated_as_missing`).
- Problem: the old code ran `navigate cruise stop <id>`. `cruise_stop_or_ended` has no ID, so these tests now run `navigate cruise stop` with no ID. The tests no longer use the `stop ID` path, and this change is not in the contract or the handoff.
- Reproduce: `git diff -U6 | grep -B8 -A3 'stop", &id\]'` in the worktree shows `- let _ = s.ok(&["navigate", "cruise", "stop", &id], &[]);` / `+ cruise_stop_or_ended(&s);`.
- Expected: these two tests stop the same issue as before (`stop <id>`), in the strict form (see lead-1).

## Verified claims

- Test 1 (`tests/cli.rs:22948-22975`): read; the loop breaks only when every `Stop: {id} round 01: failed\n` is in the collected output, within `LONG_LIMIT`. Mutant `render_stop_block` returns nothing for `failed` stops (`src/loop/engine.rs:1520`): test 1 failed at `tests/cli.rs:22965` with `dead sessions were not handled` after 120.83 s. Caught.
- Test 2 (`tests/cli.rs:16918`): uses the helper at its end; read. Under the lead-1 mutant the test passes with both files, as the contract asks (a run that ended by itself is accepted).
- Test 3 (`tests/cli.rs:16816-16838`): read; waits for the exact `Step: closer A, agent codex, round 01, waits for the close of B` line, in either order.
- `engine_start_saved` (`tests/cli.rs:63948-63954`): also needs `started=1` as the last line. Product: `src/loop/engine/driver.rs:2285-2286` writes `answered=0` then `started=1` as the last writes of a start; `progress_set_in` (`src/loop/engine.rs:769`) moves the key to the end. Probe: 800 ms sleep between these two writes. New file: the 3 users passed (`3 passed`). Old file: `loop_accept_changes_needed_refuses_in_work_run` (`:64332`) and `loop_accept_changes_needed_refuses_after_cruise_takes_rework` (`:64025`) failed. The three callers wait while the dev session is held at a gate (`ready`), so no later engine write can move `started=1`.
- Same forms of the close wait: `tests/cli.rs:71301-71310` and `75068-75074` now wait for the full `Step: closer` line; read.
- `.contains("Next: none\n")` changed to `ends_with` at the session-limit sites: stricter; the full suite passes.
- Product code unchanged: `git status --short` shows only `M tests/cli.rs`.
- Under load: 10 rounds of the four tests at the same time, with 22 busy CPU loops on 22 CPUs: 40 runs, 0 failures (6.9 s max).
- Gates in the worktree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0 (cli 1015 passed, 1 ignored; 14 + 117 + 23 other).
- Contract notes: the contract has no `Contract notes:` IDs; handoff says `None`.
- Mutants: test 1 "fails when a stop is never printed" (caught); stop refusal mutant against the helper sites (not caught, lead-1). Test 3 and `engine_start_saved` are test-side waits; checked by the delay probes above, not by product mutants.
- Case list:
  - files missing, unreadable, not made by the tool, empty: `engine_start_saved` reads with `unwrap_or_default`, so a missing file is false and the wait goes on; not used further here, because only test code changed.
  - a tool failing in the middle of a change: not used here, because no product write path changed.
  - parallel work: checked by a probe (four tests at the same time under load; the diff applies to the current `main`).
  - the repository (submodules, nested checkouts, renames, long histories): not used here, because the change is in test waits only.
  - the system (other OS, git version, long paths, case-insensitive file system): not used here; one test file, Linux only here; the macOS run is in "Not verified".
  - a run started again or stopped in the middle: checked by a probe (lead-1 stop mutant).

## Not verified

- The old forms of test 1 and test 3 failing under a forced delay. My 1500 ms sleeps in `wait_cruise` (after the events were taken, and after the stops were collected) did not make the old file fail (3 runs each); the new file passed. A delay between the driver writing the last stop file and the cruise call reading the stops (for example in the test harness's driver) would confirm the race point. The handoff does not say the old form failed for these two.
- macOS and Rust 1.89 runs: not run here. `cargo +1.89 test --locked` and a macOS run would confirm.
