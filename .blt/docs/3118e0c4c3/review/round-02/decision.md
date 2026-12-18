# Decision: B192, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Keep an agent that was only busy available in the round (lead-1)

- Change: An entry of the role's list that was passed over because its agent was at the `sessions` limit stays available for that role and round. After a usage limit of the chosen agent, the engine takes a free entry that had no usage limit in that round; if such an entry is only busy, the issue waits for its agent. `no agent left` comes only when each entry of the list had a usage limit. `Agents tried:` names only agents that were started. With no `sessions` key the behavior does not change.
- Where: `src/loop/engine/driver.rs` (`start_named_role`, usage limit part of `process_completed`); `tests/cli.rs`.
- Done when: a test with `dev` list `claude`, `codex`, `"sessions": {"claude": 1}`, two issues at `--parallel 2` and a usage limit of `codex` shows that the second issue prints `waits for agent claude`, then starts with `claude`, with no `no agent left` stop, and both issues close; the test fails with the round 02 code; a test shows `no agent left` when each entry had a usage limit with `sessions` set; gates pass.

### D2 (P2) Do not hold the close lock while the closer waits for an agent (lead-2)

- Change: An issue whose closer waits for an agent does not hold the close lock of the project. Closes still run one at a time, and the closer still starts only with the lock.
- Where: `src/loop/engine/driver.rs` (close step of `decide_and_act`, `start_named_role`); `tests/cli.rs`.
- Done when: with the closer's agent at its limit and the cruise issue at `waits for agent claude`, `blt-loop close` by hand of another accepted issue gets the lock at once; a closer started with `blt-loop session start ID close` that has the only `claude` session closes its issue while a cruise closer waits for `claude`, then the cruise issue closes; the tests fail with the round 02 code; gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Verdict `accepted` of report 2 | Its claims on round 01 D1 and D2 are confirmed, but it did not check a usage limit after a busy agent or the close lock during a wait (lead-1, lead-2). It has no findings to judge. |

## Decided by the person

No contract or scope point needs a decision; the contract is not changed.

## Sources

- `.blt/docs/3118e0c4c3/review/round-02/audit-lead.md` (lead-1: D1, lead-2: D2)
- `.blt/docs/3118e0c4c3/review/round-02/audit-2.md` (no findings)
- `.blt/docs/3118e0c4c3/review/round-02/handoff.md`
- `.blt/docs/3118e0c4c3/review/round-01/decision.md` (D1 and D2 done)
