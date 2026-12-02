# Decision: B56, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Test catches a changed topic order (lead-1)

- Change: add a test (or extend `forget_removes_one_topic_and_keeps_the_rest`) where at least two topics come after the removed one, for example remove the first of four topics, and check the exact `recall` list or the exact memory.md text. Do not change product code for this.
- Where: tests/cli.rs:1633 `forget_removes_one_topic_and_keeps_the_rest`; product line src/commands.rs:3077.
- Done when: with src/commands.rs:3077 changed to `mem.entries.swap_remove(index);` in a copy, `cargo test --quiet --test cli forget_` fails; with the real code it passes. The handoff names the test and the assertion line.

### D2 (P3) Wrap README.md paragraph (lead-2)

- Change: wrap the memory paragraph in README.md:74-78 so no line is longer than about 78 characters, with the same words.
- Where: README.md:77.
- Done when: `awk 'NR>=74 && NR<=78 {print length}' README.md` prints no value above 80, and `git diff main -- README.md` shows only the wrap change in that paragraph besides the `forget` text.

All gates pass after the changes: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --quiet`.

## Rejected points

| Point | Reason |
| --- | --- |
| Add `blt forget TOPIC` to the agent workflow text (`blt start` output, SPEC.md:412-414) | Not in the contract. The person decided: not in B56; the person will add a separate issue. |
| memory.md is written again in the normal form after `forget` (hand-edited blank lines and `>` without space change) | Content and order of other topics stay; `remember` does the same. The person accepted it for contract point 1; no change. |

## Decided by the person

- Workflow text: not in B56 (answer 1 in .blt/docs/3aa1f0/questions/02-lead.md).
- Normal-form rewrite of memory.md: accepted, no change (answer 2).
- No contract point is changed; the description of B56 stays as it is.

## Sources

- .blt/docs/3aa1f0/review/round-01/audit-lead.md (the only report; no other auditor reports)
- .blt/docs/3aa1f0/review/round-01/handoff.md
- .blt/docs/3aa1f0/questions/02-lead.md (question and answer)
