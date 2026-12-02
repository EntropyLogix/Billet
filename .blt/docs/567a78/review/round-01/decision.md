# Decision: B62, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Test that status uses the last line of a session

- Change: Add a test in which `sessions.jsonl` has two lines for the same role and round with a different agent, model or effort (for example a session that ends again after an answer with other values in its last line, or a file prepared by the test). `blt-loop status` must show the values of the last line, not of the first. Change no product code for this.
- Where: tests/cli.rs (near `loop_sessions_run_the_agents`, tests/cli.rs:10990); the point under test is `made_by`, loop/bin/loop:3101.
- Done when: the new test passes; with loop/bin/loop:3101 changed from `tail -n 1` to `head -n 1` it fails (give the test name and the failing line in the handoff); the gates from the README pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Report 2, "Not verified": lines longer than one atomic write may break under parallel appends | Real lines are about 300 bytes; no real case found. The person chose no change and no new issue. |
| Report 2, "Not verified": `blt-loop session stop` during `record_session` | Same last-writer result as the old code; not a regression. The person chose no change and no new issue. |

## Decided by the person

- 2-1: make it change D1 (recommended option).
- The two "Not verified" points: no change in this round, no new issue (recommended option).
- No contract point of B62 is changed.

## Sources

- .blt/docs/567a78/review/round-01/handoff.md
- .blt/docs/567a78/review/round-01/audit-2.md (finding 2-1, used)
- .blt/docs/567a78/review/round-01/audit-lead.md
