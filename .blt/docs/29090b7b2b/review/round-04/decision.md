# Decision: B251, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Refuse accept while an engine run drives the next round's dev

- Change: Extend round-03 D1 to its whole case group. In an active run of kind `work` or `cruise`, also a cruise started again after `navigate cruise stop`, refuse accept on a `changes needed` round while the engine runs or is about to start the dev of the next round. Keep the refusal until the next round is submitted or the run ends. Make no writes on refusal (decision, issue, `run`, `engine`). Keep direct accept outside an active run, the queued-answer refusal, and the same-run taken-rework refusal.
- Where: `src/loop/accept.rs:855,879`, `src/loop/engine.rs:1120-1139`, `src/loop/engine/driver.rs:676-681,933,1339`
- Done when: A test runs `blt-loop work ID` with round 01 `changes needed`, pauses dev round 02, and accept exits 2 with no writes; on release, round 02 is submitted and the run uses it. A test stops a cruise after `rework` is taken, starts the cruise again, pauses the restarted dev round 02, and accept exits 2 with no writes; on release, round 02 is submitted and the run uses it. The tests at `tests/cli.rs:61170,61280,60837,61395,58832` still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Mutant M1 survives | Equivalent: `add_changes_needed_accept` adds the accept choice again when the stop is read, so the shown stop is the same. |
| Mutant M11 survives | Equivalent for that one call: accept clears the stale stop; the stronger mutant M14 is caught. |

## Decided by the person

No new contract text or scope change. D1 is inside the contract: accept must end the dev claim and the loop must go on to the closer, and round-03 D1 says a taken rework wins. The navigator's round-03 note says to ask for changes only for faults in normal use that break the contract; lead-1 is such a fault (the contract invites accept "outside cruise", for example during `work`). Contract points stay as they are: authority of the person or navigator, the three choices on fresh and old stops, reason and changes not done in the same decision, direct accept of the last current `changes needed` round, the no-round refusal (with reopen), the move from the dev claim to the closer, and the full test gates.

## Sources

Only `audit-lead.md` was used; no other report was present or in progress. `lead-1` goes to D1. Round-03 D1 (same run) and D2 (reopen) are done and checked by tests and mutants. All gates pass.
