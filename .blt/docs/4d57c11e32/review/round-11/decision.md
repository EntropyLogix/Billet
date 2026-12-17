# Decision: B190, round 11

## Verdict

changes needed

## Changes

### D1 (P3) lead-1: The check again after the take of events, in both cruise wait paths, has no test

- Change: add a test for the check after the take in each cruise wait path. Make the window between the peek and the take certain in the test (for example a test pause between them, as `BLT_LOOP_TEST_CLOSE_PAUSE` does), so the last close line comes in that window. No product behavior change.
- Where: `src/loop/engine.rs:1302-1309` (`wait_cruise_issue`); `src/loop/cruise.rs:285-290` (`wait_cruise`); tests near `tests/cli.rs:13436` and `:13529`.
- Done when:
  - a test where the last close line of the run comes between the peek and the take in `session wait ID` (ID closed earlier): the call that takes it has `Run ended: 2 issues: 2 closed, 0 stopped` and ends with `Next: none`; it fails in each run when the `continue` after the take in `wait_cruise_issue` is removed;
  - the same for `navigate cruise` (`wait_cruise`): the call that takes the last close line has the end lines and `Next: none`; it fails in each run when the `continue` after the take in `wait_cruise` is removed;
  - the four tests of round 11 (`tests/cli.rs:13436`, `:13463`, `:13507`, `:13529`) still pass; the full suite passes; no `_engine` process stays.

## Rejected points

| Point | Reason |
| --- | --- |
| `work ID` and `navigate cruise ID` at the same time (rejected in rounds 09 and 10) | Still not reproduced; not changed this round. No change without proof. |
| Time out while the end is due (audit "Not verified") | Not reproduced. With a wait of about 9 minutes and an end in milliseconds it does not come in normal use, and the next call prints the end lines and `Next: none` (design decision 20). |

## Decided by the person

No contract or scope point needs a decision: D1 adds tests for code that already meets design T8 and decision 20. Contract points changed by the person's decision: none. Reports used: the lead report; no other report was written and none was in progress.

## Sources

- `blt show B190`; `.blt/docs/4d57c11e32/design.md` (T8, decision 20); `.blt/docs/4d57c11e32/review/round-11/handoff.md`; `.blt/docs/4d57c11e32/review/round-10/decision.md`; `.blt/docs/4d57c11e32/review/round-11/audit-lead.md`; `AGENTS.md`.
- Code read: `src/loop/cruise.rs` (`wait_cruise`, `has_stop_line`), `src/loop/engine.rs` (`cruise_issues_remain`, `closed_ids`, `run_end_due`, `wait_work`, `wait_cruise_issue`), `src/loop/engine/driver.rs` (close step, `pause_after_close_write`), tests `tests/cli.rs:13436-13560`.
- `wait_work` compared by `diff` with a full read of `src/loop/engine.rs` at 2026-12-17 16:27 UTC from a session transcript: byte-equal.
- Gates in `/config/workspace/Billet-b190` with the default `TMPDIR`: fmt pass, clippy pass, full suite pass; no `_engine` process left.
- 6 mutants, 2 probes and a stress run (40 of 40) in `/tmp/b190-r11-lead/` (deleted at the end).
