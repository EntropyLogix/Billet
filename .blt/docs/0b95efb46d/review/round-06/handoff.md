# Handoff: B228, round 06

## Summary

D1 of round 05 is fixed, and the whole class with it. One helper, `in_run` (`src/loop/engine.rs:106`), takes the end lock, compares the run ID with the one the command holds, runs the read or write, and frees the lock. It never holds the lock during a wait. If the run is gone or is another run, the helper returns `None`: nothing is taken, no signal, and the command prints what it has and `Next: none` (`print_run_gone`, `src/loop/engine.rs:166`). Every use of a cruise run file in `navigate cruise` and `session wait` now goes through it, or through the end lock that `take_cruise_end` already holds.

## Changes

- `src/loop/engine.rs`: `lock_run` (lock, then compare ID and check the run dir exists), `in_run`, and wrappers `peek_in_run`, `consume_in_run`, `record_in_run`, `queue_in_run`, `print_run_gone`. `take_cruise_end` uses `lock_run`. `run_end_due` and `cruise_issues_remain` take the run ID. `wait_cruise_issue` uses the wrappers; the old check at the top of the loop is removed (the peek does it on every turn).
- `src/loop/cruise.rs`: `wait_cruise` gets the run ID from its caller (the start path passes the ID it wrote; the existing-run path reads it once) in `Attached`. Add and stop paths read and write queue, settings and roles through `in_run`. `issue_table` takes the queue already read.
- `tests/cli.rs:23137` `loop_old_live_reader_keeps_a_new_cruise_run`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 `Done when`, for `session wait` and for `navigate cruise` | `tests/cli.rs:23137`, both kinds. Old cruise with B1; the reader pauses (`BLT_LOOP_TEST_END_GATE`) just before it takes live events in `consume_in_run`. In other calls: `navigate cruise stop`, `navigate cruise` (prints `Run ended:`, dir removed), then a new cruise with a B3 stop and its driver. The gate opens. The old reader prints exactly `Next: none\n`, stderr is empty (no bell), and `events.offset` is byte for byte as before. A new `navigate cruise` then prints the B3 stop and gives one bell. Passes. |
| The test finds the fault | Mutant: `lock_run` without the ID compare. The test fails (`session: old reader signal: [7]`). Code restored; test passes again. |
| Tests of rounds 03 to 05 | `loop_cruise_old_end_reader_keeps_a_new_run`, `loop_session_wait_keeps_its_own_cruise_run`, `loop_cruise_end_retry_and_second_reader`, `loop_cruise_restart_collects_new_stops_in_one_signal` pass in the full suite. |
| Fallback for old issue state with no saved ID | `wait_cruise_issue` takes the saved ID, else the current one (`.or_else(|| read_run_id(&paths))` in `wait_cruise_issue`). Full suite passes. |
| Item 5: a new run takes the lock when it clears the old one | `src/loop/cruise.rs:718` `lock_cruise_end` before the clearing of the files, the new ID, queue, roster, settings; freed at the end of the start block. Unchanged; read in code. |
| Contract points 1 to 4 | No change to the setting, the texts or the configurator. Full suite passes. |

## Places that use a cruise run file

Place: what protects it. "Run ID" means the ID the command holds; the check is under the end lock.

`session wait` (`wait_cruise_issue`, `src/loop/engine.rs:1882`):
- `engine.rs:1923` peek of events and offset: `peek_in_run`.
- `engine.rs:1934`, `1972` read of events, write of offset: `consume_in_run`.
- `engine.rs:1960`, `1983` read of events and offset, `end`; later write of offset, `stop-shown`, removal of the dir: `take_cruise_end` and `finish_cruise_end`; the end lock is held until the output is printed.
- `engine.rs:2028` write of `stop-shown` (and the signal): `record_in_run`.
- `engine.rs:1588` read of `queue` for the end test (`run_end_due`): `queue_in_run`; `None` counts as "not due", then `consume_in_run` ends the call.
- `engine.rs:1953` read of `driver.pid`, `paths.end` checks (`1919`, `1939`, `1982`): decisions only. A wrong `end` check is caught by `take_cruise_end`. `ensure_cruise_driver` keeps its own driver lock and touches no file of the old run; it starts a driver only for the run that is there.

`navigate cruise` wait (`wait_cruise`, `src/loop/cruise.rs:280`):
- `cruise.rs:299` peek: `peek_in_run`.
- `cruise.rs:316`, `358` consume: `consume_in_run`.
- `cruise.rs:336`, `365`, `449` (`ended_run_read`) take of the end: `take_cruise_end`.
- `cruise.rs:345` read of `queue`: `queue_in_run` (no new lock when `end_hold` holds it).
- `cruise.rs:383` read of `events` (`stop_block_announced`): `in_run` (no new lock when `end_hold` holds it).
- `cruise.rs:430` write of `stop-shown`: `record_in_run`.
- `issue_table` no longer reads the queue; it uses the one read at `cruise.rs:345`.
- `paths.end` checks at `cruise.rs:295`, `321`, `364`, `500`, `506`, `830`, `993`: decisions only; each use of the result goes through the helpers above.

`navigate cruise ID...` on a running run (`src/loop/cruise.rs:526`, `577`): read of `settings`, `roles`, `queue`, and write of `queue` and `roster` plus the issue states: one `in_run` each. The issue states are written inside the same `in_run` as the queue, so an issue is not left half added.

`navigate cruise stop` (`src/loop/cruise.rs:853`, `890`, `969`): read and write of `queue`: `queue_in_run`, `in_run`. If the run is gone, it prints the stops it has and `Next: none`.

`navigate cruise ID...` start of a new run (`src/loop/cruise.rs:718`): takes the end lock to clear and write the run. Unchanged.

Not on the list (not `navigate cruise` or `session wait`): `answer.rs:24`, `engine.rs` `in_live_cruise_run` and `remove_from_cruise_queue` (`session answer`, `work`, `session stop`). They read `settings`, `end` and `queue`; `remove_from_cruise_queue` writes `queue`. Not changed in this round.

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --offline --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo clippy --offline --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet`: 14 + 76 + 824 passed, 1 ignored; 23 passed; 0 failed.
- `cargo +1.89 test --offline --locked --quiet`: the same counts; 0 failed.
- `git diff --check`: exit 0.

## Disputed

None.

## Unrelated problems recorded

None. One note for the lead: `answer.rs`, `in_live_cruise_run` and `remove_from_cruise_queue` have the same class of fault in principle (check, then use). They are outside `navigate cruise` and `session wait`, so they are left as a proposal for B226.

Worktree: /config/workspace/Billet-b228
Branch: b228-signal-also-when-work-or-cruise-stops-off-by-default
Fingerprint: HEAD ce893c41d7b1149b653b9559d1f1359c200cfb27 diff 870ff517d5a9 untracked e69de29bb2d1
