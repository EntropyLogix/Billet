# Handoff: B123, round 02

## Summary

`receive` goes on after its push whether GitHub updates the pull request
base SHA or keeps the old one.

## Changes

- Add a test for the old base SHA after the push. Share the merge checks
  with the test that shows the new base SHA.
- Keep the round 01 fix. `receive` checks the base branch on `origin`
  and the target repository and branch, not the pull request base SHA.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Do not compare the pull request base SHA | `git grep -n -F '.base.sha' -- loop` found no match. The CI run link and the pull request list use an old base SHA in passing cases (`tests/cli.rs:27185-27231`, `tests/cli.rs:27678-27705`). |
| Keep the target repository and branch checks | `loop/bin/loop:4054-4065` checks the name and branch; `loop/bin/loop:4125-4134` checks the repository ID again. Both CI lookup paths keep the branch and ID checks (`loop/bin/loop:5093-5097`, `loop/bin/loop:5150-5155`). |
| A push that updates the base SHA gets CI approval and merges | `loop_receive_repairs_and_comments` (`tests/cli.rs:27293-27294`) sets the fake `gh` to show the new base. The shared test checks the new SHA and the order: push, approve CI, merge (`tests/cli.rs:27189-27233`). |
| D1: The pushed head works with the old base SHA | `loop_receive_repairs_with_stale_pr_base` (`tests/cli.rs:27287-27289`) keeps the old SHA. The shared test checks the old SHA, the new head, and the order: push, approve CI, merge (`tests/cli.rs:27177-27233`). The fixture does not move `origin/main` during the run before merge. It checks that the merge sets `origin/main` to the pushed head (`tests/cli.rs:27273-27281`). |
| D1: The test catches a base SHA check after the push | In a temporary copy, add a check in `receive_wait_own_pushed_head` that requires `.base.sha` to equal `RECEIVE_BASE` when GitHub shows the pushed head. `cargo test --locked --quiet --test cli loop_receive_repairs` then exits 101. The old-SHA case fails at the new check after `Pushed:`; the new-SHA case passes. Both pass without the check. |
| A real base move on `origin` stops `receive` | The live tip check and the final fetch still compare the `origin` tip with the start tip (`loop/bin/loop:4125-4130`, `loop/bin/loop:5366-5383`). `loop_receive_ci_and_merge_gates` checks the error and no approval or merge for an early move, and no merge or local `main` change for a late move (`tests/cli.rs:27633-27664`). |
| README development gates | All commands in `Checks run` passed. The receive tests use a fake `gh`; not verified on live GitHub. |

## Contract notes

None.

## Checks run

- `git diff --check`
- `sh -n loop/bin/loop`
- `cargo fmt --all -- --check`
- `CARGO_NET_OFFLINE=true cargo clippy --locked --quiet --all-targets -- -D warnings`
- `CARGO_NET_OFFLINE=true cargo test --locked --quiet --lib --test cli` (13 library tests, 322 CLI tests)
- `CARGO_NET_OFFLINE=true cargo +1.89 test --locked --quiet` (13 library tests, 322 CLI tests)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b123
Branch: b123-do-not-stop-receive-when-github-updates-the-pull-request-base
Fingerprint: HEAD 9ffffde2d4e8f310b26a725b2aa2909024677dea diff 8c324874433d untracked e69de29bb2d1
Change: 9b4d131bb625cf8e3252b22d8083b7cd1e7a0f9a
