# Handoff: B89, round 02

## Summary

D1 done: the rule now names the command `work` (`work B89`), not the word, and says that "take over the work on B89" is not clear.

## Changes

- `loop/roles/invoke.md:13-18`: `work` starts only for the command `work` (`work B89`) or words such as "run the whole loop" or "run the supervisor". Words such as "take over", "continue" or "do" an issue are not clear, also with the word "work" ("take over the work on B89"): ask which role or `work`, and recommend the next step from `{{LOOP}} status ID`.
- `loop/README.md:284-289` ("Roles from words"): the same rule.
- `tests/cli.rs:11734-11735` and `tests/cli.rs:15793-15794`: assert the new sentences.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract 1 / D1: invoke.md names the command `work`; "take over the work on B89" not clear; ask with next step | `tests/cli.rs:11734-11735` (`loop_invoke_prints_the_value_and_its_rules`, output of `blt-loop invoke`) and `tests/cli.rs:15793-15794` (`loop_shows_people_only_the_usage_forms`, `invoke.md`); both pass |
| Contract 2 / D1: README same rule | read `loop/README.md:284-289`; `grep -n 'the word \`work\`' loop/README.md loop/roles/invoke.md` prints nothing |
| Contract 3: Basic English, short | read the diff: one bullet of 6 lines in invoke.md, the same sentences in README; not verified by a test |

## Contract notes

none in the header

## Checks run

- `cargo fmt --check`: exit 0
- `cargo clippy -q --all-targets -- -D warnings`: exit 0
- `cargo test -q`: exit 0 (213 + 11 passed, 0 failed)

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b89
Branch: b89-start-work-from-words-only-when-the-person-asks-for-the-whole-loop
Fingerprint: HEAD 4324ee00104d13d99aa81845032a76211c39e676 diff 621bec7827b6 untracked e69de29bb2d1
Change: 4172fbeada9f7a4dc2f3b0137a31b7cf8e6fd49e
