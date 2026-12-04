# Archive: B74

## Work

All text for agents was reviewed against the AGENTS.md rule: Basic English, few tokens, clear, one meaning. Order: conflicts, rules said twice, sentences with more than one meaning, length; `src/instructions.rs` first. One language rule is now in `SKILL.md`; "read only" has one meaning in `auditing.md`; repeated rules are kept in one place. Behavior did not change. `review.md` in this issue's documents lists each conflict and rule said twice with the choice made, and the size of each file before and after.

## Decisions

- The length of refusal messages of `loop/bin/loop` and error messages in `src/*.rs` was taken out of scope: an agent sees them only on an error, and the longest five had nothing to cut.
- The rules lost when the language rule moved were put back.
- The person fixed the R11 line of `review.md` by hand, in place of a new round.

## Rejected points

None.

## Commits

584ecf0 Review the text for agents before the release

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/99224f/review.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/99224f/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/99224f/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/99224f/review/round-01/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/99224f/review/round-02/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/99224f/review/round-02/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/99224f/review/round-02/handoff.md'
