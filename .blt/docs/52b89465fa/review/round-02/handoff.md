# Handoff: B132, round 02

## Summary

`receive` still reads CI for the exact head with `gh api`. This round keeps the merge gate closed when both check lists are empty, uses the newest commit status across case changes, and makes the page test depend on `--paginate`.

## Changes

- D1: Stop with a reason and `Next:` when neither API reports a check. Keep the separate workflow run check. Either API alone can supply a green result.
- D2: Match commit status contexts without regard to ASCII case. Keep the first status in the API's newest-first order.
- D3: Give the fake check API a separate second-page file and return it only with `--paginate`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Read CI through `gh api` and merge with an old `gh` | `tests/cli.rs:26894-26909` checks both API paths for the head SHA, no `pr checks`, and a merge pinned to that SHA. The fake rejects `pr checks` with `unknown flag: --json`. `tests/cli.rs:27462-27472` checks the query after a new head is pushed. |
| Check `gh` features at start | `tests/cli.rs:25182-25192,27664-27681` checks early stops with the version and `Next:` update hint. No live `gh` call or sync fetch runs on these stops. |
| No `gh pr checks` call | `git grep -n -F 'gh pr checks' -- loop/bin/loop`: no match (exit 1). |
| D1: Stop with no results | `tests/cli.rs:27933-27945` gives `receive` a proven green workflow and no check results. It checks the stop, `Next:`, and no merge call. The fresh issue merges with only check runs (`tests/cli.rs:26754-26774`); the case at `tests/cli.rs:27977-28013` merges with only commit statuses. |
| D2: Use the newest status across case changes | `tests/cli.rs:27968-28013` checks that a newer `CI` failure stops a merge and a newer `ci` success allows it, with an older status of the opposite case. Non-ASCII case pairs were not checked. |
| D3: Read a second page only with `--paginate` | `tests/cli.rs:27946-27962` checks a canceled second-page run, then a short response. In a copy, removing `--paginate` made `loop_receive_ci_and_merge_gates` fail at line 27957 (exit 101): it got `unexpected check run data` instead of `a check that is not green`. |
| README gates | See Checks run. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`, `git diff --check`, and `cargo fmt --all -- --check`: passed.
- `cargo clippy --offline --quiet --locked --all-targets -- -D warnings`: passed.
- `cargo test --offline --quiet --locked --lib --test cli` and `cargo +1.89 test --offline --quiet --locked`: both passed with 336 tests each.
- The page mutant ran in a copy. No live GitHub calls ran.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b132
Branch: b132-read-ci-state-in-receive-without-gh-pr-checks
Fingerprint: HEAD 1fa99b62da7b7dbde1a8cfbeed50eec8a7f90d75 diff b3f78bb17ef4 untracked e69de29bb2d1
