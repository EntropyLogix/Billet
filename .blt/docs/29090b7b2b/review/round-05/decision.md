# Decision: B251, round 05

## Verdict

accepted

## Changes

None.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 (P3): in a `work` run, the refusal at a round limit stop says `session wait`, not the way to accept (answer `stop`, then accept); README does not say the active-run rule | Not a fault in normal use that breaks the contract: the refusal is what round-04 D1 asked for, accept works after `answer ID stop` (probe), and no data is at risk. Per the navigator's round-05 note, it goes into one proposal for later work, not into another round. |
| lead-2 (P3): `loop/README.md:929` is not wrapped (103 characters) | Text form only; the closer or the proposal of lead-1 can wrap it. |
| Mutants M1, M3, M4 survive | Equivalent: a `work` run has no `changes needed` stop and moves old stops aside; no reachable stop has the current round, no role and no token while the issue is `claimed` after `changes needed`. |
| Merge conflict with current `main` in `src/loop/engine/driver.rs:664` | Not a finding: `main` moved after the base. Both blocks are independent; the closer keeps both in `git rebase main` and runs the gates. |

## Decided by the person

No new contract text or scope change. Contract points stay as they are: authority of the person or navigator, the choices on fresh and old `changes needed` stops, reason and changes not done in the same decision, direct accept of the last current `changes needed` round outside an active run, the no-round refusal (with reopen), the move from the dev claim to the closer, and the full test gates. The navigator's round-05 note (cruise.rework 351) set the bar: changes only for faults in normal use that break the contract.

## Sources

Only `audit-lead.md` was used; no other report was present or in progress. Round-04 D1 is done: both case tests pass, mutants M2 and M15 are caught, and the rest of the case group was checked by reading and probes. All contract points have caught mutants (M5-M13, M16). Gates pass: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` (14, 80, 908 with 1 ignored, 23 passed, 0 failed). `lead-1` and `lead-2` are P3 and are rejected for this round, for one proposal.
