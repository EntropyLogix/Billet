# Handoff: B89, round 01

## Summary

Words start `work` only when the person asks for the whole loop. Unclear words ("take over", "continue", "do") make the agent ask which role or `work`, with the next step from `blt-loop status ID` as the recommendation.

## Changes

- `loop/roles/invoke.md`: one new rule (4 lines) after "Start only a role ...".
- `loop/README.md` ("Roles from words"): the same rule in the paragraph after the table.
- `tests/cli.rs`: the new rule is asserted in two tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. `invoke.md`: `work` only for the whole loop by name; unclear words: ask, recommend next step from status | `tests/cli.rs:11734-11735` (`loop_invoke_prints_the_value_and_its_rules`, output of `blt-loop invoke` with `"invoke": "here"`/`"session"` contains both sentences); `tests/cli.rs:15793-15794` (`loop_shows_people_only_the_usage_forms`, `loop/roles/invoke.md` contains both sentences); both pass |
| 2. Same rule in `loop/README.md` "Roles from words" | `loop/README.md:284-288`, read in diff; not asserted by a test |
| 3. Basic English, role file not longer than needed | 4 added lines in `invoke.md`, no other line changed (`git diff --stat`: 4 insertions); not verified by a tool |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --check`: exit 0
- `cargo clippy --all-targets -- -D warnings`: exit 0
- `cargo test`: exit 0, 11 + 213 passed, 0 failed

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b89
Branch: b89-start-work-from-words-only-when-the-person-asks-for-the-whole-loop
Fingerprint: HEAD 4324ee00104d13d99aa81845032a76211c39e676 diff 763ff2adf382 untracked e69de29bb2d1
