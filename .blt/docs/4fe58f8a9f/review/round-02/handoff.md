# Handoff: B137, round 02

## Summary

The two round-01 test findings are fixed: the waiting-list test now checks
number order and root scope, and a new test checks that a running session
with an unanswered question is not listed. The product code is unchanged
from round 01.

## Changes

- `tests/cli.rs`: `loop_status_lists_the_loops_that_wait_for_the_person`
  uses IDs B2 and B10 and has a waiting session of another root; new test
  `loop_status_does_not_list_a_running_session_with_a_question` covers a
  running session with an unanswered question.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: a running session with an unanswered question is not listed | `tests/cli.rs:18240` `loop_status_does_not_list_a_running_session_with_a_question`: `session one` with `FAKE_ACT=sleep`; writes the question file; `status` is `No loop waits for the person.\n`; after `session stop`, `status` lists `B1: question for the person in .blt/docs/<key>/questions/01-dev.md` with the same pending question. `cargo test --locked --test cli loop_status_` passed. Mutant: removed `session_running(&dir) ||` from `src/loop/session_state.rs:549`; the test failed at `tests/cli.rs:18263` (`left: "B1: question for the person in ..."` vs `right: "No loop waits for the person.\n"`); restored. |
| D2: number order and root scope of the list | `tests/cli.rs:18161` `loop_status_lists_the_loops_that_wait_for_the_person` adds 10 issues, asserts handles `("B2", "B10")`, starts waiting sessions on B2 and B10 and expects B2 first. It starts a waiting session in the `swaiting-other` root with shared `XDG_STATE_HOME`, asserts that root's `status` lists it, and asserts the main root's `status` does not list it. `cargo test --locked --test cli loop_status_` passed. Mutants: text sort (`a.id.cmp(&b.id)`) failed at `tests/cli.rs:18224` with `B10` before `B2`; scanning all root hash directories failed at `tests/cli.rs:18201` with the other root's line; both restored. |
| Gates from README | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` all passed; counts under Checks run. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet`: passed (14, 60, 631 passed and 1 ignored, 23).
- `cargo +1.89 test --locked --quiet`: passed (14, 60, 631 passed and 1 ignored, 23).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b137
Branch: b137-tell-the-person-when-a-loop-waits-for-them
Fingerprint: HEAD b40e8b5d7b90a9b5c8ec27372187df9a3d219dd6 diff 8e23b0555cfa untracked ba4dcd8ef96c
Change: edd2a298fee66e9678000e4013088572a136e5de
Change base: b40e8b5d7b90a9b5c8ec27372187df9a3d219dd6
Change tree: 96f69215ea897b32db6d3e12bc2fbd471cb1bab3
