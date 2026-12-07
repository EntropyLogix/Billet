# Handoff: B112, round 01

## Summary

The closer can go on when main moves forward and the accepted diff and untracked files stay the same. In a linked worktree, blt-loop checks and saves the gate base.

## Changes

- In the main checkout, list commits since the handoff. Keep the gate result for `.blt`-only commits. For other commits, tell the closer to run the gates before the first step and stop if one fails.
- On a branch, `--check-base` says if the gates must run again. After they pass, `--gates-passed` saves the checked base for that branch tip. The closer does not copy hashes.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Main moves with only `.blt` changes | `tests/cli.rs:14695`: names the commit, says `Gates: still valid`, and closes without a new gate run. |
| Main moves with other changes | `tests/cli.rs:14719`: names the commit and says `Gates: run again`. In the test, a failed sample gate leaves HEAD and review as they were; a passed gate lets the closer finish. `tests/cli.rs:14745` and `:14772` also cover reverted commits. |
| Main diff, untracked files, or history no longer match | `tests/cli.rs:14808` and `:14837`: each case refuses and writes no `Change:` line. |
| Branch base changes and saved gate result | `tests/cli.rs:14523`: checks the printed commands for code and `.blt`-only moves. Before a save the gates are still due; after a save they stay valid on that base. The test runs with the registry at the top and in a subdirectory. |
| Main moves before or during branch gates | `tests/cli.rs:14634`: saves the base that was checked, not the new tip of main. A later rebase needs a new check, and a save for a stale branch tip is refused. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`: passed.
- `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`: passed.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b112
Branch: b112-check-in-blt-loop-if-the-closer-can-go-on-when-main-moved
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff f7ed4f004b41 untracked e69de29bb2d1
