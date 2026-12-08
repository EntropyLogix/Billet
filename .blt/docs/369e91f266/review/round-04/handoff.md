# Handoff: B136, round 04

## Summary

`contribute` can now prove two `receive` rebases when a single
rebase cannot replay the same change. The contract did not change.

## Changes

- Try the final base first, then try chains of upstream bases. Check and
  replay each `Renumber` at its step. Compare the final commit trees,
  authors, dates, and messages. Push only with a lease on the exact tip
  that passed the check.
- Stop if no chain matches within 256 tries. Try bases seen during
  fetch first when looking for a base between the start and end.
- Test a forged `Renumber` that changes a second path, and test a
  close retry when both rounds have no code.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: prove two `receive` rebases | `tests/cli.rs:26186-26272` runs two `receive` pushes, after a rename and after a rewrite, and syncs after each one. The original local PR branch stays put until `contribute`. The same PR is updated, upstream stays put, and the renamed file has both edits. With only the final base in the search, the test fails at the unknown-tip refusal. |
| Keep the lease and refuse other tips | `tests/cli.rs:25629` refuses an unknown tip. `tests/cli.rs:26276` checks that a remote push during the gates stops `contribute` without losing the new tip. `loop/bin/loop:8260` leases the exact checked tip. |
| D2: refuse a second path in the first `Renumber` | `tests/cli.rs:26069-26141` keeps the extra-note test and adds `extra.txt` to the first of two number changes without changing the issue file. `contribute` refuses without a push or PR edit. When the path check is removed, the test fails because `contribute` succeeds on that forged tip. The real tips with zero, one, and two number changes still pass. |
| D3: retry two empty closes | `tests/cli.rs:25930-26007` checks exactly two `code commits: none` notes after the second close fails after cleanup, and again after the retry closes the issue. With `cc_prior` set to empty, the test fails because there is only one note. |
| Record and send both closes | `tests/cli.rs:25704-25925` checks both exact close notes, both code commits in order, and both edits on the PR after a rename. When upstream already has the old code, the PR sends only the new code. An upstream revert still stops the send. |
| Make a fresh worktree after reopen | `tests/cli.rs:25754-25759` checks that `dev` makes the new worktree at current main and keeps it on a repeat run. The old worktree and branch were removed at close. |
| Fork guides | `CONTRIBUTING.md:44-51` and `loop/README.md:496-503` give the steps: sync, reopen, record findings, do a new round, and send it again. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`, `git diff --check "$(git merge-base HEAD main)"`,
  and `cargo test --locked --quiet --test cli loop_contribute`: passed on
  the final diff, with 20 tests in the last command.
- `cargo fmt --all -- --check`,
  `cargo clippy --locked --quiet --all-targets -- -D warnings`,
  `cargo test --locked --quiet --lib --test cli`, and
  `cargo +1.89 test --locked --quiet`: passed before the last shell
  guard. Each full suite ran 13 library and 328 CLI tests. No Rust
  file changed after those checks.
- Ran each test in a scratch copy with its D1, D2, or D3 check removed.
  The three tests failed as noted in Evidence. The worktree kept only
  the four issue files.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b136
Branch: b136-support-the-contributor-s-rework-after-receive-asks-for-changes
Fingerprint: HEAD 1fa99b62da7b7dbde1a8cfbeed50eec8a7f90d75 diff 6a7e2eefbaf3 untracked e69de29bb2d1
