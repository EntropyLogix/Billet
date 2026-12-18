# Decision: B186, round 06

## Verdict

changes needed

## Changes

### D1 (P2) Keep no place and show the peak wait for a preparation role (lead-1)

- Change: a marker of a preparation role that waits for peak (`designer`, `architect`, `contract-audit`) counts while that role is still the next step of the issue, also when `next_step_kind` is `Dev`. An issue that only waits for peak in such a role shows `waits until <time> (<agent>)` in the Issues table, says no old role is running, and takes no parallel place; another issue starts when a place is free.
- Where: `src/loop/engine.rs:217-245` (`peak_wait_role_needed`), and a CLI test in `tests/cli.rs`.
- Done when: a CLI test with agent shims and a fixed clock at `2026-12-21T01:30:00Z` (two prepared issues, `--parallel 1`, the first issue needs designer then architect with architect `peak_hours` `mon-fri 01:00-04:00`, the second issue is prepared with all roles free) shows the architect wait line for the first issue, its table row `waits until 2026-12-21 04:00 UTC (claude)` with no old role as running, the second issue starting `dev` while the first waits, and the test fails on the code of round 06. Cover designer and contract-audit preparation waits too.

### D2 (P2) Check that the waiting issue starts after the holder frees its place (lead-2)

- Change: add an assertion to `loop_cruise_peak_hours_after_the_peak_waits_for_a_free_place` that the holder's close line is before the waiting issue's lead start. The test passes with this assertion.
- Where: `tests/cli.rs:14598-14611` (`loop_cruise_peak_hours_after_the_peak_waits_for_a_free_place`).
- Done when: the test asserts `Step: closer <holder>, agent claude, round 01, closed` before `Step: lead <waiting>, agent claude, round 01, started`, and still fails on the code of round 05.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-3: the full test gate did not pass under host load | Not caused by the B186 diff: the failing tests use 1 second waits, the host load average is 122 to 171 on 22 cores from other work, and the failed peak tests and a failed engine test pass alone. No B186 code change. Rerun the full gate on a quiet host and record the result. |

## Decided by the person

No contract or scope point needs a decision: D1 follows from the contract ("When a role would start in the peak hours of its agent ... it waits until the peak ends") and round-01 D1, round-03 D2 and round-04 D2; D2 completes the round-05 D1 test. Advice: keep D1 and D2 in B186. No answer was collected before this decision. The contract is not changed.

## Sources

- `cd /config/workspace/Billet && blt show B186`
- `.blt/docs/8b56b8750b/review/round-06/handoff.md`
- `.blt/docs/8b56b8750b/review/round-05/decision.md`
- `.blt/docs/8b56b8750b/review/round-06/audit-lead.md` (lead, this report): lead-1: D1; lead-2: D2; lead-3: rejected.
