# Handoff: B97, round 02

## Summary

D1 done: the test now has a `review` issue with an open blocker. Product code did not change in this round.

## Changes

- `tests/cli.rs`, test `grouped_list_shows_reasons_of_proposed_and_claimed_issues`: added `review blocked` (claimed, depends on the open blocker, then `review`). Header list is now REVIEW (1), PROPOSED (2), CLAIMED (3), OPEN (1), BLOCKED (1). Exact row `  ID review P2 - review blocked` is asserted, with no reason.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs` test above: header assert and exact row assert for the review issue. Mutation: I added `Status::Review` to the `matches!` in `src/commands.rs:2443`; the test failed at the row assert. I reverted it; the test passes. |

## Contract notes

## Checks run

- `cargo fmt --check`: ok
- `cargo clippy --all-targets -- -D warnings`: ok
- `cargo test`: 221 passed, 13 passed, 0 failed

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b97
Branch: b97-show-blockers-of-proposed-and-claimed-issues-in-blt-list
Fingerprint: HEAD 8d81bb8eeebd872788407caa0f75df98d5bbeb71 diff bf85703afcaf untracked e69de29bb2d1
Change: a5236c8c14fe731de3ea97e4c19ed748706f19d7
