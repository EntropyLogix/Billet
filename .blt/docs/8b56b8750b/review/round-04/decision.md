# Decision: B186, round 04

## Verdict

changes needed

## Changes

### D1 (P2) Start a waiting auditor when its peak ends, also while another auditor runs (lead-2)

- Change: when an extra auditor waits for peak and its peak ends, or one of its entries gets free, cruise starts it at once, also while another extra auditor of the same issue runs. The lead still starts only after all extra auditors are done. The issue takes one place. The rules of round-03 D1 and D2 stay: one wait line for each role, and a running session keeps the place.
- Where: `src/loop/engine/driver.rs` (`tick_cruise`, `drive_issue`, the extra auditors part of `decide_and_act`), and a CLI test in `tests/cli.rs`.
- Done when: a CLI test with `audit-2` free and running (`CRUISE_SLEEP=audit-extra:N`) and `audit-3` in peak, with the driver started again at a clock after the peak, finds the `audit-3` start line before the `audit-2` result line, exactly one start of each auditor in `cruise-calls`, and no `Step: lead` before both are done; the test fails on the code of round 04.

### D2 (P3) Show a peak wait in the Issues table only while it is true (lead-1)

- Change: the row shows `waits until` only for a role that waits for a peak now. After the peak ends, an issue with no free place shows `waits for a free place`. The marker of a role that is not needed any more changes neither the row nor the place.
- Where: `src/loop/cruise.rs:216-226` (`table_row`), the marker helpers in `src/loop/engine.rs:175-220`, `src/loop/engine/driver.rs`, and CLI tests in `tests/cli.rs`.
- Done when: a CLI test with two issues and `--parallel 1`, both in peak and then started again at a clock after the peak while the first runs `dev`, shows `waits for a free place` for the second and no `waits until` row; a second test writes the report of the waiting auditor by hand and finds no `waits until` row after the lead starts; both tests fail on the code of round 04.

### D3 (P3) Correct the text about a usage limit in peak (lead-3)

- Change: say that after a usage limit cruise takes the next entry that is not in peak and did not hit a usage limit; only if there is none, it waits until the peak ends and prints the wait line. Remove "waits for the peak of". Basic English.
- Where: `loop/README.md:719-721`, `loop/roles/navigator.md:155-157`, and the snapshots that hold the navigator text.
- Done when: both texts say this, `waits for the peak of` is in neither file, and the snapshot tests pass.

The gates from the README pass after all changes, `cargo +1.89 test --locked` included. A failure of `loop_modes_same_steps_and_stops` with two `preparation` stop lines is a known fault of the base code: run the suite again and write both results in the handoff.

## Rejected points

| Point | Reason |
| --- | --- |
| Verdict `accepted` of report 2 | Probes reproduce lead-1 to lead-3. Report 2 has no findings to judge. Its note under "Not verified" about an old wait time in the Issues row is now confirmed as lead-1. |

## Decided by the person

No answer was collected before this decision. No contract point is changed. Advice given to the person:

- D1: keep it in this issue; the contract says "it waits until the peak ends".
- CPU use of a long peak wait: not in this issue; a new issue if the person wants it.
- The unstable test `loop_modes_same_steps_and_stops`: not in this issue; a new issue, because the fault is in the base code.

## Sources

- `cd /config/workspace/Billet && blt show B186`
- `.blt/docs/8b56b8750b/review/round-04/handoff.md`
- `.blt/docs/8b56b8750b/review/round-03/decision.md`: D1 to D4 are done.
- `.blt/docs/8b56b8750b/review/round-04/audit-lead.md` (lead, finished): lead-1: D2; lead-2: D1; lead-3: D3.
- `.blt/docs/8b56b8750b/review/round-04/audit-2.md` (auditor 2, finished): no findings.
