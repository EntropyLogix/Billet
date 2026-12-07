# Handoff: B106, round 02

## Summary

`blt-loop receive N` now runs in sh. It audits the exact diff, checks the
base and head itself, and stops before a push or CI approval when it can.
There is no branch protection lookup.

## Changes

- Move receive into `loop/bin/loop`. Remove the separate helper and its
  install step. Keep the diff-only audit and exact-head GitHub CI gate.
- Check rebase merge settings and active `ci.yml` before audit for PRs
  that can merge. Check them again before a push or CI approval.
- Fetch the base and check ancestry before the head-matched rebase merge.
- Audit a workflow change at its merge base even if the fork is behind
  and does not let the maintainer edit. Leave its head unchanged.
- Name logged-in `gh` in the README and installer help.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. Main, login, and exact checkout | `tests/cli.rs:26494` checks missing `gh`, login before PR reads, dirty or ahead main, and running sessions and locks. `loop/bin/loop:3572,3825` pins the default branch and checks the detached head. |
| 2. Contract by changed paths | `tests/cli.rs:25965,26048` checks open to closed, title and text, other keys and files, documents only, issue removal, and both protected files. `loop/bin/loop:4095` checks adds and removals as separate paths, including both sides of a rename. |
| 3. Repair and comment | `tests/cli.rs:26187,26309` checks a key added on both sides, a taken number, a gap, the one-path renumber commit, a known issue, and consent with an unchanged or moved head. A standalone rebase conflict was not verified. |
| 4. Diff only and fresh reports | `tests/cli.rs:25704` checks audit order, exact SHAs, no GitHub token in agent sessions, no hook or filter, and fresh untracked reports next to a planted report. `tests/cli.rs:26048,26227` checks workflow changes, a rename away, and a stale fork without edit access: audit, with no push, approval, or merge. |
| 5. Stops and lease push | `tests/cli.rs:26309` checks that acceptance precedes the lease push, which names the fork, branch, and both SHAs. `tests/cli.rs:26910` checks that a failed lease keeps the author's tip. `tests/cli.rs:26697` checks that disabled rebase or CI stops a prepared repair without an audit, push, or approval. |
| 6. CI for the exact PR and head | `tests/cli.rs:26619` checks missing, failed, stale, and unclear CI, plus a waiting run and both fallback proofs of identity. It checks no approval for a stale run or after a base move. `tests/cli.rs:26309` checks acceptance, push, approval, then merge. The full ten-minute wait was not tested end to end. |
| 7. Rebase merge and main | `tests/cli.rs:25704` checks the exact head flag, no protection or rules lookup, and local fast-forward. `tests/cli.rs:26749` checks no merge and no local move when origin advances after green CI. `tests/cli.rs:26928` checks `Verdict: merged` and a local next step if main cannot move. |
| 8. Verdict and next step | `tests/cli.rs:25704,26309,26494,26619` checks success, changes needed, refusal, login, and effects reported before a later stop. |
| 9. Entry, help, and requirements | `tests/cli.rs:20166,26935` checks install, usage, invalid arguments, slash form, and invoke settings. `README.md:31` and `install.sh:15` name logged-in `gh`. The loop guide, contributing guide, and site describe the owner step. |
| D1. Sh | `git ls-files -co --exclude-standard loop/bin` lists only `loop/bin/loop`. `grep -rin python loop README.md install.sh` finds nothing. The receive fixtures pass, including an interpreter sentinel. |
| D2. No branch protection | `tests/cli.rs:25704,26749` checks a merge without protection data and a stop after a base move. `loop/bin/loop:5010,5030` fetches the base, checks ancestry, and matches the head on merge. |
| D3. Early stops | `tests/cli.rs:26619` checks the queue, disabled rebase, and inactive CI before audit or any remote change. `loop/bin/loop:4688,4903,5250` checks the active workflow ID before a push and CI approval. Checks that need a new head run after the push. |
| D4. Requirements | `README.md:31` and `install.sh:15` name `gh` for receive. `loop/install.sh` still installs when `gh` is missing. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop && sh -n loop/install.sh` and `git diff --check`: pass.
- `cargo +1.89 fmt --all -- --check`: pass.
- `cargo +1.89 clippy --locked --quiet --all-targets -- -D warnings`: pass.
- `cargo +1.89 test --locked --quiet`: pass, including all 297 CLI tests.
  The suite used a fresh `TMPDIR` outside the checkout (B114).
- A scratch sh probe passed input to the watchdog child and stopped a
  long child with status 124. `git status --short` showed only B106 work
  in the worktree after the probes.

## Disputed

None. Live GitHub and live audit agents were not tested. The audit fixtures
cover Claude and Codex, not Antigravity. The merge command pins the head;
the remote base check and merge are separate calls.

## Unrelated problems recorded

- B114 already records the test scratch path problem. No new issue.

Worktree: /config/workspace/Billet-b106
Branch: b106-receive-a-pull-request-from-a-fork-with-blt-loop-receive
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff 365eb5c9bb4e untracked 15192bf10b58
Change: fe661f7b2a9648b83af7eef58243ec2b71c14db2
