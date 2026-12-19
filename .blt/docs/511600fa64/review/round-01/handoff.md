# Handoff: B203, round 01

## Summary

The contribute file list no longer uses git rename detection.
Git always lists a removed issue file as D and a new issue file as A.

## Changes

- `src/loop/sync/contribute.rs`: `Contribution::files` runs
  `git diff --name-status --no-renames` instead of `-M`.
- `tests/cli.rs`: `loop_contribute_marks_every_secret_pattern_without_rename_detection`
  expects `A config.pem (looks like a secret)` and `D config.txt`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Done when the test does not depend on rename detection | `tests/cli.rs:38977` `loop_sync_takes_the_owner_s_notes_on_an_issue_open_upstream` passes. Its Files check at `tests/cli.rs:39049` now gets D/A from `--no-renames`. Source: `src/loop/sync/contribute.rs:1041`. |
| Same cause, same path | `rg -n 'b"-M"' src/loop` finds no matches after the change. Other git file lists in `src/loop` already use `--no-renames`. |
| Secret check still covers renamed paths | `tests/cli.rs:41372` `loop_contribute_marks_every_secret_pattern_without_rename_detection` passes: `A config.pem (looks like a secret)` and `D config.txt`, and the error names `config.pem`. |
| Named flaky test | `cargo test --test cli loop_sync_takes_the_owner_s_notes_on_an_issue_open_upstream` passed. |
| Full test suite | `cargo test --locked` passed: 7 `test result: ok`, 0 failed. |
| Rust 1.89 test suite | `cargo +1.89 test --locked` passed: 0 failed. |
| Format and lints | `cargo fmt --all -- --check` passed. `cargo clippy --locked --all-targets -- -D warnings` passed. |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked`
- `cargo +1.89 test --locked`
- `blt-loop fingerprint`

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b203
Branch: b203-fix-flaky-test-loop-sync-takes-the-owner-s-notes-on-an-issue-open-upstream
Fingerprint: HEAD 5da351b54972363f1abcac7cc167505b627922a2 diff 93b3ce8a199a untracked e69de29bb2d1
Change: 1a58ed5fbfdc78cc63b681c9e16fc9cde06b091f
Change base: 5da351b54972363f1abcac7cc167505b627922a2
Change tree: f9bc37e2c2e4179bf28944a1c71a62f9a352aa08
