# Decision: B70, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Wrap the two long lines (2-1, lead-3)

- Change: wrap the stop rule paragraph and the closer paragraph again, with the same words, like the lines around them (at most about 78 characters).
- Where: `loop/roles/closer.md:23`, `loop/README.md:414`
- Done when: `awk 'length > 80' loop/roles/closer.md` prints nothing; `awk 'FNR>=390 && FNR<=420 && length>78' loop/README.md` prints nothing; the `loop_closer` prose rules still pass.

### D2 (P3) Give the GATED update one meaning (lead-2)

- Change: replace "If they pass, NEW is now GATED." with "If they pass, set GATED to NEW." and change the same prose rule in `loop_closer`.
- Where: `loop/roles/closer-branch.md:24`, `tests/cli.rs:11479`
- Done when: `grep -n "NEW is now GATED" loop/ tests/` finds nothing; `cargo test --test cli loop_closer` passes with the new prose rule.

### D3 (P3) Test the pathspec with a registry in a subdirectory (lead-1)

- Change: add a closer test where the registry is in a subdirectory (as `main/sub` in other closer tests) and main gets a commit with only files of that registry after the rebase; the printed step 3 `git diff` prints nothing.
- Where: `tests/cli.rs`, near `loop_closer_merges_again_when_main_moves`
- Done when: the new test passes; with the step 3 pathspec changed to `':(exclude).blt'` in a copy, the new test fails. Name the test and its assertion line in the handoff.

## Rejected points

| Point | Reason |
| --- | --- |
| Handoff dispute: GATED starts again at BASE after a new closer session | Accepted as is: the gates only run more, which is safe; the contract does not ask to keep GATED between sessions. |
| Not verified: the agent counts 3 failed merges | Agent behavior with no script state; the prose rule is tested. No change. |

## Decided by the person

- D1, D2, D3: accepted.
- Contract point changed: Change, point 1 (the gate rule). The pathspec is now `':(glob,exclude)**/.blt/**'`, with the sentence "This pathspec also leaves out a registry in a subdirectory, as in step 1." The person approved the exact text; `blt update B70` and a lead note were run.

## Sources

- `.blt/docs/892f59/review/round-01/handoff.md`
- `.blt/docs/892f59/review/round-01/audit-2.md`
- `.blt/docs/892f59/review/round-01/audit-lead.md`
