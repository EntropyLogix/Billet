# Decision: B89, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Name the command `work`, not the word (lead-1)

- Change: in the rule, words start `work` only for the command `work` (`work B89`) or words such as "run the whole loop" or "run the supervisor". Words such as "take over", "continue" or "do" an issue are not clear, also when they have the word "work" in them ("take over the work on B89"): ask which role or `work`, and recommend the next step from `{{LOOP}} status ID`. Keep it short (contract item 3).
- Where: `loop/roles/invoke.md:13-16`, `loop/README.md:284-288` ("Roles from words"), and the asserted sentences in `tests/cli.rs:11734-11735` and `tests/cli.rs:15793-15794`.
- Done when: both files no longer say "the word `work`"; both say the command `work` and that "take over the work on B89" is not clear; the two tests assert the new sentences in the output of `blt-loop invoke` and in `invoke.md`; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` exit 0.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

- Contract item 1 changed (person said yes in this session): `work` starts for the command `work` (`work B89`), not for the word; words such as "take over", "continue" or "do" are not clear also with the word "work" in them ("take over the work on B89"). Registry updated with `blt update B89`; note by lead.

## Sources

- `.blt/docs/4155c8/review/round-01/audit-lead.md` (the only report of this round): lead-1 accepted as D1.
- `.blt/docs/4155c8/review/round-01/handoff.md`
