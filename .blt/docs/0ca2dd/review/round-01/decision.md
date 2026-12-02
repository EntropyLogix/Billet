# Decision: B60, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Make the test check the number order of `blocks` every run

- Change: change `show_lists_the_issues_an_issue_blocks` (or add a test) so that `Blocks:` and JSON `blocks` are checked in number order with waiting issues whose key order is not their number order in every run (for example B2 and B10 waiting, or keys set so key order differs). Product code stays as it is. Source: lead-1.
- Where: tests/cli.rs `show_lists_the_issues_an_issue_blocks`.
- Done when: deleting the `waiting.sort_by(...)` line in src/commands.rs, or sorting by key, makes the test fail in each of 5 runs; with the real code it passes; gates pass.

### D2 (P3) Wrap the README paragraph

- Change: wrap README.md:443-448 like the text around it (lines near 78 characters). Text stays the same. Source: lead-2.
- Where: README.md:446.
- Done when: `awk 'length>80{print FNR}' README.md` does not list lines of that paragraph.

## Rejected points

| Point | Reason |
| --- | --- |
| A dependent issue file with conflict markers is not in `Blocks:` and gives no warning | Matches SPEC.md "every usable issue" and how `show` treats other bad files; `blt check` reports them. Not a finding. |

## Decided by the person

No contract or scope point needed a decision; the contract is not changed. The lead decided D1 and D2 inside the contract.

## Sources

- .blt/docs/0ca2dd/review/round-01/audit-lead.md (only report in this round)
- .blt/docs/0ca2dd/review/round-01/handoff.md
