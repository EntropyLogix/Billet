# Decision: B186, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Keep no place for a started issue after its peak wait ends (lead-1)

- Change: when a role waited for peak and its peak ends while another issue holds all parallel places, a started issue does not take a place or run a role until a place is free. With `--parallel 1` and B1 running dev, B2 waits for a free place and starts its lead only after B1 ends.
- Where: `src/loop/engine/driver.rs:323-325` (`issue_waiting_peak`), `src/loop/engine/driver.rs:341-359` (`issue_active_place`), `src/loop/engine.rs:247-271` (`peak_wait_active`), and a CLI test in `tests/cli.rs`.
- Done when: a CLI test with two prepared issues, a fixed clock in peak, B1 running `dev` (`CRUISE_SLEEP=dev:N`), B2 with a prior role and a peak wait, and a restart at a clock after the peak with `--parallel 1` shows no B2 lead or closer start before B1's dev ends; B2 starts after B1 frees the place; the test fails on the code of round 05.

### D2 (P3) Show `waits for a free place` for a started issue after its peak wait ends (lead-2)

- Change: after the peak ends, a started issue with no free place shows `waits for a free place` in the Issues table, not its last role as `running` and not `waits until`.
- Where: `src/loop/cruise.rs:216-244` (`table_row`), and a CLI test in `tests/cli.rs`.
- Done when: a CLI test with a started issue waiting for peak and another issue holding the only place shows `  <id>  waits for a free place` for the waiting issue at a clock after the peak, with no `waits until`; the test fails on the code of round 05.

### D3 (P2) Check the fingerprint before `start_due_extras` starts an extra auditor (lead-3)

- Change: `start_due_extras` checks `fingerprint_stop` like `decide_and_act` before starting pending extra auditors. On a mismatch it writes the `fingerprint` stop and starts no extra auditor.
- Where: `src/loop/engine/driver.rs:362-393` (`start_due_extras`), and a CLI test in `tests/cli.rs`.
- Done when: a CLI test with audit-2 running and audit-3 waiting peak, a changed worktree against the handoff fingerprint at a clock after the peak, shows `Stop: <id> round 01: fingerprint` and no audit-3 start; the test fails on the code of round 05.

### D4 (P3) Correct the probe lines in the handoff evidence (lead-4)

- Change: the evidence entries name the lines where the probes actually fail: `tests/cli.rs:14389`, `14455` and `14524` with their messages, not `14393`, `14461` and `14531`.
- Where: `.blt/docs/8b56b8750b/review/round-05/handoff.md:39-41` (correct the file or use the right lines in the next handoff).
- Done when: the three probe entries name the failing assertion lines and messages that running the probes gives.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No other reports or rejected points. |

## Decided by the person

No contract or scope point needs a decision: D1 and D2 follow from the contract ("it waits until the peak ends") and round-01 D1 and round-04 D2; D3 and D4 fix round-05 behavior and evidence. Advice: keep all four in B186. No answer was collected before this decision. The contract is not changed.

## Sources

- `cd /config/workspace/Billet && blt show B186`
- `.blt/docs/8b56b8750b/review/round-05/handoff.md`
- `.blt/docs/8b56b8750b/review/round-04/decision.md`
- `.blt/docs/8b56b8750b/review/round-05/audit-lead.md` (lead, this report): lead-1: D1; lead-2: D2; lead-3: D3; lead-4: D4.
- No other auditor reports in round 05; the lead audit is the only report.
