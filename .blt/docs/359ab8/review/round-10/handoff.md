# Handoff: B38, round 10

## Summary

Test that both role prompts show the exact new text before the approved update.

## Changes

- D1: Use one ordered check for both rendered prompts in `crew_review_loop`.
- Remove the separate checks for the same steps from both tests. The role prompts and contract stay unchanged.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `crew_review_loop` checks the full sequence at `tests/cli.rs:7236-7242`. It checks the developer at `tests/cli.rs:7614` and the lead at `tests/cli.rs:7846`. |
| D1 baseline | `cargo test --locked --test cli crew`: 54 passed. |
| D1 M10 | In a scratch copy, put the developer's update and yes rule before the exact text rule. `cargo test --locked --test cli crew` exited 101: 53 passed; only `crew_review_loop` failed at `tests/cli.rs:7236`. |
| D1 M13 | Restore the developer prompt in the scratch copy and make the same change only to the lead prompt. `cargo test --locked --test cli crew` exited 101: 53 passed; only `crew_review_loop` failed at `tests/cli.rs:7236`. |

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo test --locked --lib --test cli`: 11 library tests and 123 CLI tests passed.
- `cargo +1.89 test --locked`: 11 library tests and 123 CLI tests passed; no doc tests.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `git diff --check`: passed.

Tests used the worktree's `tmp/` as `TMPDIR`. An empty `tmp/.git` and `GIT_CEILING_DIRECTORIES=$PWD` kept the test fixtures out of the linked worktree's Git context. The scratch copy and test files were removed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b38
Branch: b38-let-crew-roles-act-on-contract-decisions
Fingerprint: HEAD 3e0a77f947fc6c83727359aac275410a0dc51d2c diff 30784aec1a73 untracked e69de29bb2d1
