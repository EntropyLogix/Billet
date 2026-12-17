# Decision: B190, round 10

## Verdict

changes needed

## Changes

### D1 (P2) lead-1: The "last close" rule of the wait paths depends on a run state written after the close line; no test catches it

- Change: one rule for both wait paths (`wait_cruise` and `wait_cruise_issue`): an issue whose `Step: closer ID, ..., closed` line is in the events of this call counts as done, also when it is not the issue of `session wait ID`. The call that sees the last close of the run waits for the end and prints the end lines (design T8) and `Next: none`. Add a test pause between the close line and `state=closed` in the driver (as `BLT_LOOP_TEST_PAUSE_FILE` does) so the tests hit the window in each run.
- Where: `src/loop/cruise.rs:270-296` (`wait_cruise`); `src/loop/engine.rs:1241-1320` (`wait_cruise_issue`); `src/loop/engine.rs:985-1005` (`cruise_issues_remain`); `src/loop/engine/driver.rs:679-680`; tests `tests/cli.rs:13436`, `:13463`, `:57330`.
- Done when:
  - a test with the pause: cruise of one issue; the `navigate cruise` call that has the close line has `Run ended: 1 issue: 1 closed, 0 stopped` and ends with `Next: none`; it fails with the done list empty (`&[]`) in `wait_cruise`;
  - a test with the pause: cruise of B1 and B2 (`--parallel` 1); after B1 closed, the `session wait B1` call that has `Step: closer B2, ..., closed` has `Run ended: 2 issues: 2 closed, 0 stopped` and ends with `Next: none`; it fails on today's code;
  - a test that fails in each run (not only under stress) when `wait_cruise_issue` stops at a final run state of its issue with no other issue remaining;
  - `tests/cli.rs:13463` (wait stops at the first close while another issue runs) still passes; the full suite passes; no `_engine` process stays.

## Rejected points

| Point | Reason |
| --- | --- |
| `work ID` and `navigate cruise ID` at the same time (rejected in round 09) | Still not reproduced; the handoff's code read (`busy_issue` with no issue lock) agrees with mine. No change without proof. |

## Decided by the person

No contract or scope point needs a decision: D1 makes the code meet design T8 and decision 20 as they are. Contract points changed by the person's decision: none. Reports used: the lead report; no other report was written and none was in progress.

## Sources

- `blt show B190`; `.blt/docs/4d57c11e32/design.md` (T8, decision 20); `.blt/docs/4d57c11e32/review/round-10/handoff.md`; `.blt/docs/4d57c11e32/review/round-09/decision.md`; `.blt/docs/4d57c11e32/review/round-10/audit-lead.md`; `AGENTS.md`.
- Code read: `src/loop/cruise.rs` (`wait_cruise`, `busy_issue`), `src/loop/engine.rs` (`cruise_issues_remain`, `wait_cruise_issue`), `src/loop/engine/driver.rs` (`process_completed`, `finish_cruise`, `decide_and_act`, test pauses), `src/loop/close.rs` (`reload_close_issue`, `close_finish`, `close_rebase_entry`, `close_gate_entry`).
- Gates in `/config/workspace/Billet-b190` with the default `TMPDIR`: fmt pass, clippy pass, full suite pass; no `_engine` process left.
- Stress runs, 5 mutants and 2 probes in `/config/workspace/Billet/tmp/b190-r10-lead/` (deleted at the end).
