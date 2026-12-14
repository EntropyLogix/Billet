# Handoff: B160, round 01

## Summary

Configured every CLI test Git repository to disable automatic maintenance. The shared `disable_git_maintenance` helper writes `maintenance.auto=false` and `gc.auto=0` after repository creation. `git_repo`, `closer_git`, and the remaining local repository constructors use it.

## Changes

- Updated `tests/cli.rs` only.
- Separate Git directories configure the actual worktree repository.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Shared helper | `tests/cli.rs` `disable_git_maintenance` runs `git config maintenance.auto false` and `git config gc.auto 0` and asserts success. |
| `loop_session_does_not_start_a_gone_role_again` | `cargo test --locked --test cli loop_session_does_not_start_a_gone_role_again` passed. The test uses `mode_project`, which calls the helper. |
| `loop_closer_conflict_handles_two_stops_in_one_rebase` | `cargo test --locked --test cli loop_closer_conflict_handles_two_stops_in_one_rebase` passed. `Closer` uses `closer_git`, which configures each new repository. |
| Full Linux suite | `cargo test --locked` passed: 489 passed, 1 ignored. |
| Formatting and lint | `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` passed. |
| macOS proof | Not verified. `billet-mac` was not available in this session, so the required five full runs and twenty isolated runs are pending there. |

## Contract notes

No contract notes were listed.

## Checks run

The two named tests passed individually. The full test suite, formatter, and clippy passed on Linux.

## Disputed

The macOS repetition requirement remains unverified because no `billet-mac` access was available.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b160
Branch: b160-fix-flaky-macos-cli-tests-with-long-git-histories
Fingerprint: HEAD 4069546ac16e02baccc40974bd13d2ef55cce36e diff edd784b614c6 untracked e69de29bb2d1
