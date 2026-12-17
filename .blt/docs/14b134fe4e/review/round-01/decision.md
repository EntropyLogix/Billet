# Decision: B194, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Test missing declared topic files when `topics/` is missing (lead-1)

- Change: add a test for notes made by blt-loop where `index.md` declares a topic and the `topics/` folder is missing: the command refuses with the foreign-file message and the notes do not change.
- Where: `tests/cli.rs` (near the new tests at lines 45200-45326)
- Done when: the test fails with mutant M5 of lead-1 (the `declared` check runs only when `exists(&tdir)`) and passes with the full code.

### D2 (P2) Test a symlink `topics` path (lead-2)

- Change: add a test with `topics` as a symlink to a folder in `general` and in a chapter: the command refuses with the foreign-file message and the notes do not change.
- Where: `tests/cli.rs` `loop_navigator_refuses_topics_that_is_not_a_plain_folder` (line 45279)
- Done when: the test fails with mutant M6 of lead-2 (`is_dir` replaces `plain_dir` for the `topics` checks) and passes with the full code.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

No contract or scope point needs a decision: D1 and D2 keep the contract as it is. The contract is not changed.

## Sources

- `.blt/docs/14b134fe4e/review/round-01/audit-lead.md` (the only report: lead). No other auditor reports in this round.
- lead-1: D1. lead-2: D2.
