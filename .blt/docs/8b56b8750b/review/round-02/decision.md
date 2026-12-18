# Decision: B186, round 02

## Verdict

changes needed

## Changes

### D1 (P2) A peak wait at close prints no close-wait line (lead-1)

- Change: while an issue waits for peak hours at the close step, it prints only the peak wait line and its Issues row stays the peak wait row. It prints no `waits for the close of <other>` and does not enter the close-lock path until the peak ends. Another issue still closes during the wait (round-02 D2 stays). Add an assertion to the D2 test that B1 prints no close-wait line for B2.
- Where: `src/loop/engine/driver.rs:1195-1252` (`busy_holder` branch before the peak check), `src/loop/cruise.rs:216-224` (`table_row`), `tests/cli.rs:13973-14020` (`loop_cruise_peak_hours_close_wait_releases_the_close_lock`).
- Done when: in that test B1's output has `Step: closer B1, agent codex, round 01, waits until 2026-12-21 04:00 UTC` and no `waits for the close of B2`; B2 closes; the test catches a mutant that restores the close-wait line during the peak wait; the gates from the README pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No other finding. |

## Decided by the person

No contract or scope point needs a decision: D1 is a behavior fix that the contract already requires ("prints one line: agent, time it waits until"). No answer was collected in this session; the lead's advice (accept lead-1) is the decision. The contract is not changed.

## Sources

- `cd /config/workspace/Billet && blt show B186`
- `.blt/docs/8b56b8750b/review/round-02/handoff.md`
- `.blt/docs/8b56b8750b/review/round-01/decision.md`
- `.blt/docs/8b56b8750b/review/round-02/audit-lead.md` (lead, finished). No other auditor reports in this round.
- lead-1: D1.
- Round-01 decision D1 to D4: done (see "Verified claims" of `audit-lead.md`).
