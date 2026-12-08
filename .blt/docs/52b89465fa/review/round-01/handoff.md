# Handoff: B132, round 01

## Summary

`receive` reads checks through the GitHub API. `receive` and `contribute` check the `gh` options they need before they use GitHub.

## Changes

- Read check runs and commit statuses for the exact commit to merge. Read all pages. Keep the workflow run check and use only the newest status for each context.
- Use local `gh --help` calls to check commands and options. If a check fails, show the `gh` version and a `Next:` line to update `gh`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Read CI for the head SHA with `gh api` | `tests/cli.rs:26676` checks both API paths for that SHA. `tests/cli.rs:27456` checks the path after a new head is pushed. |
| Keep the check gate | `tests/cli.rs:27764` checks that a pending run, a canceled run on page two, a short list, and a latest failed status stop the merge. It also checks that skipped and successful runs with a latest successful status allow it. |
| Check `gh` at start | `tests/cli.rs:25164` and `tests/cli.rs:27619` check the version and update hint for missing options. They check that neither command has made a live `gh` call. The `contribute` test also checks that sync did not fetch. |
| No `gh pr checks` call | `git grep -n -F 'gh pr checks' -- loop/bin/loop` found no match (exit 1). |
| Merge with an older `gh` | The fake `gh` rejects `pr checks` with `unknown flag: --json`. `tests/cli.rs:26676` checks that `receive` reads CI, merges, and never calls `pr checks`. |
| README gates | Formatting, Clippy and both Rust test suites passed. See Checks run. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`: passed on the final diff.
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: passed before the final help format and test changes.
- `cargo test --quiet --locked`: 336 passed before the final help format and test changes. The final diff passed 9 `receive` tests and the `contribute` test for missing options on stable Rust.
- `cargo +1.89 test --quiet --locked`: 336 passed on the final diff.
- All ten local help probes passed with `gh` 2.45.0 and 2.106.1. An unknown command and an unknown option failed the probes as expected. No live GitHub calls were made.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b132
Branch: b132-read-ci-state-in-receive-without-gh-pr-checks
Fingerprint: HEAD 1fa99b62da7b7dbde1a8cfbeed50eec8a7f90d75 diff 3b19d3129773 untracked e69de29bb2d1
