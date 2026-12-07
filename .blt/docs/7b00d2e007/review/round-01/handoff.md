# Handoff: B123, round 01

## Summary

`receive` goes on when GitHub updates `base.sha` after the fork push.

## Changes

- Ignore the pull request `base.sha` in live checks and CI lookup.
- Keep the base repository and branch checks. Use Git on `origin` to detect base moves.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Ignore the pull request `base.sha` at every step | `loop/bin/loop`: no `.base.sha` reads or comparisons. `tests/cli.rs:27184-27220` uses a stale SHA in the CI link; `tests/cli.rs:27654-27683` uses a stale SHA in the pull request list. Both merge. |
| Keep the base repository and branch checks | `loop/bin/loop:4054-4065` checks the repository name and branch; `loop/bin/loop:4125-4134` checks the repository ID against the first read. Both CI lookup paths still check the repository ID and branch (`loop/bin/loop:5081-5097`, `loop/bin/loop:5135-5157`). |
| A push that updates the pull request base still gets CI approval and merges | `tests/cli.rs:26188-26204` updates the fake PR base only when the fork head changes. `tests/cli.rs:27184-27227` checks the new SHA and the order: push, approve CI, merge. With the old script, this test stopped after `Pushed:` with `the base of pull request 7 moved during the run.` |
| A move on `origin` still stops the run | `tests/cli.rs:27611-27641` checks the `main on origin moved during the run` error. An early move prevents approval and merge; a later move after the push prevents merge and leaves local `main` in place. |
| README gates pass | All commands under `Checks run` passed after the fix. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`
- `git diff --check`
- `cargo fmt --all -- --check`
- `cargo clippy --locked --quiet --all-targets -- -D warnings`
- `cargo test --locked --quiet --lib --test cli` (13 library tests, 321 CLI tests)
- `cargo +1.89 test --locked --quiet` (13 library tests, 321 CLI tests)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b123
Branch: b123-do-not-stop-receive-when-github-updates-the-pull-request-base
Fingerprint: HEAD 9ffffde2d4e8f310b26a725b2aa2909024677dea diff 12e80c2b4bea untracked e69de29bb2d1
