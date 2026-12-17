# Handoff: B190, round 03

## Summary

Round 03 fixes the round-02 audit findings: `session stop` and `answer stop`
take the ID out of the cruise queue; the worktree preparation test checks
serialization; new tests cover cruise driver restart by `session wait`, the
closer close-lock release at a question, the lost stop event fallback,
duplicate IDs on add and non-empty `navigate cruise stop` lines; `answer again`
at a failed rework retries the rework in both modes; README uses `Next:`.

## Changes

- `src/loop/session.rs`: `session_stop` removes a stopped cruise issue from the
  cruise queue and prints the allowed `work` and `navigate cruise` next steps.
- `src/loop/cruise.rs`: dedupe add IDs with `seen`; render a missing stop block
  from the stop file in `wait_cruise`; give `navigate cruise stop` a fallback
  role and round when no session exists.
- `src/loop/engine.rs`: `contains_bytes` checks whether the event file already
  holds a stop block.
- `src/loop/engine/driver.rs`: a restarted cruise driver appends a missing stop
  block; `answer again` on a failed rework calls `rework_issue`; the failed
  rework stop marks role `rework`.
- `tests/cli.rs`: new round-03 tests; fixed git wrapper and worktree test;
  extended failing rework test with `answer again` in both modes.
- `loop/README.md`: `next:` changed to `Next:`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1): `session stop` removes the cruise queue ID | `tests/cli.rs:57200` `loop_engine_session_stop_removes_cruise_queue_id`: two active cruise issues, `session stop` one, queue keeps only the other, `work` starts, `navigate cruise ID` prints `Added:` and starts again. Removing `remove_from_cruise_queue` in `session_stop` fails the test at the queue assert (`B1` still in queue). |
| D2 (lead-2): worktree preparation test tests serialization | `tests/cli.rs:58100` `loop_engine_worktree_preparation_runs_one_at_a_time`: git wrapper scans args for `worktree add`; work runs keep a lead session (`lead:20`) so both worktree dirs exist; test passes in 2.80 s. With the `dev-prepare.lock` block removed it fails with `worktree preparations overlapped` at line 58129. |
| D3 (lead-3): `answer stop` removes the cruise queue ID | `tests/cli.rs:57270` `loop_engine_answer_stop_removes_cruise_queue_id`: proposed issue at `not ready`, answered `stop` while another issue runs; queue loses the ID; `work` starts and `session wait` shows the stop; `navigate cruise ID` adds it again. Removing `remove_from_cruise_queue` in `process_answer` fails the test at the queue assert. |
| D4 (lead-4): `session wait ID` restarts the cruise driver | `tests/cli.rs:57120` `loop_engine_session_wait_restarts_cruise_driver`: kills the cruise driver during `dev:4`; `session wait ID --timeout 15` prints the cruise events, restarts the driver, closes the issue, has one call each for dev, lead and closer, and starts no work driver. Removing the cruise branch in `wait_work` fails the test (prints `running`, no close). |
| D5 (lead-5): a closer question releases the close lock | `tests/cli.rs:57458` `loop_engine_closer_question_releases_close_lock`: two accepted issues; the first closer question stops; the second closer starts and closes while the first waits; output has no `waits for the close of <first>`. Removing `release_run` at the closer question stop fails the test. |
| D6 (lead-6): lost stop event prints the stop block | `tests/cli.rs:57398` `loop_engine_cruise_prints_stop_block_when_event_is_lost`: `preparation` stop, dead driver, empty `cruise/events` and no offset; `navigate cruise` prints `Stop: ID round 00: preparation` and its answer command; `status ID` agrees. Removing both stop-file fallbacks fails the test (no `Stop:` line). |
| D7 (lead-7): duplicate IDs on add | `tests/cli.rs:57326` `loop_engine_cruise_add_dedupes_ids`: active run, `navigate cruise ID ID` prints `Added:   ID` once and no `Already in the run: ID`; queue has one row. Removing the `seen` dedupe fails the test (`Already in the run` and `Added: ID, ID`). |
| D8 (lead-8): non-empty role and round in `navigate cruise stop` | `tests/cli.rs:57367` `loop_engine_cruise_stop_reports_role_and_round_without_session`: stop at `preparation` prints a non-empty role and `round 00`, not `(, round ,`. Removing the fallbacks fails the test with `Stopped: B1 (, round , not running)`. |
| D9 (lead-9): README label | `loop/README.md:666` now says `` `Next:` says `run blt-loop navigate cruise again` ``. |
| D10 (lead-10): design T5 `Next:` | Not done by the developer: D10 assigns this text-only design change to the designer; no code change is needed. |
| D11 (lead-11): `answer again` at failed rework | `tests/cli.rs:57695` `loop_engine_failed_rework_gives_failed_stop` now checks both modes with the failing `blt` wrapper: after `answer again`, `blt rework` is called once more, a `failed` stop returns, and the call count stays stable. Removing the `again` branch for role `rework` fails the test with the old `changes needed` stop. |

## Contract notes

None.

## Checks run

- `cargo fmt --all --check`: pass.
- `cargo clippy --all-targets -- -D warnings`: pass.
- `cargo test --quiet`: lib 14 passed; blt-loop unit 62 passed; cli 700 passed, 1 ignored; loop_prompts 23 passed.
- `ps -eo args= | grep -c '[_]engine'`: 0.
- `cd /config/workspace/Billet-b190 && blt-loop fingerprint`: no untracked warnings; result below.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b190
Branch: b190-one-loop-engine-with-two-modes-work-and-cruise
Fingerprint: HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 86782f6bc6ce untracked e69de29bb2d1
