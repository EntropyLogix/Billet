# Decision: B262, round 01

## Verdict

changes needed

## Changes

### D1 (P1) No `failed` stop when the rework was made in the closer session

- Change: when a closer session ends (the "not done" path, and the closer failed-start and launch-failure paths) and the history has a `rework requested:` line after that closer started, write no `failed` stop and no stop block. Start the dev of the next round, as after a lead's `changes needed` and a `rework` answer. Keep the round limit stop. Keep the clear at tick start for a rework made after the stop. From lead-1.
- Where: `src/loop/engine/driver.rs` (`process_completed` closer path near `:1104`, failed-start paths near `:880`, `:2016`, `:2050`); `tests/cli.rs` (`CRUISE_AGENT` closer branch and a new test).
- Done when: a test with a closer that runs `blt rework` in its session shows, in cruise, no `Stop: ID round 01: failed` and `Step: dev ID, agent ..., round 02, ...` in the same run; and, in work, `session wait` shows the round 02 dev steps and no `failed` stop. The test fails on the round 01 code.

### D2 (P2) Test for the work run

- Change: add a test with `blt-loop work ID` where the closer stops, then `blt rework`, and the run starts the round 02 dev. From lead-2.
- Where: `tests/cli.rs`.
- Done when: the test passes, and fails when the `clear_reworked_closer_stop(0)` call in `tick_work` is removed (mutant M3).

### D3 (P2) Test that an older rework keeps `failed`

- Change: add a test where round 01 ends with `changes needed` and a `rework` answer, round 02 is accepted, the closer stops with no rework, and `navigate cruise` run again keeps `Stop: ID round 02: failed` and starts no round 03 dev. From lead-3.
- Where: `tests/cli.rs`.
- Done when: the test passes, and fails when `skip(line_count)` in `rework_requested_after_closer_started` is changed to `skip(0)` (mutant M2).

## Rejected points

| Point | Reason |
| --- | --- |
| Not verified: fallback with no `closer-started-history` key | Only for runs started before this change; not in the contract. No proof of a fault. |
| Not verified: kill inside `clear_reworked_closer_stop`, two queued issues | Not reproduced; no proof of a fault. |

## Decided by the person

None. No contract point changed: D1 is the contract text "the issue was sent back with `blt rework` after that closer started".

## Sources

- `.blt/docs/70a06ced4d/review/round-01/audit-lead.md` (lead-1, lead-2, lead-3). No other auditor reports in this round.
