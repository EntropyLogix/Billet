# Handoff: B134, round 05

## Summary

`receive` now stops for a pending cherry-pick, revert, or `git am`
even when there is no operation head ref.

## Changes

- Check `sequencer/todo` for a cherry-pick or revert and
  `rebase-apply/applying` for `git am`.
- Use the same checks before the remote merge and the local
  fast-forward. Say to finish or stop the operation before retrying
  or pulling.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Keep changes to another issue | `tests/cli.rs:28659`: local `main` moves. The linked session stays active, and the staged claim, unstaged note, and document stay. |
| Stop for a change to the PR file or issue | `tests/cli.rs:28749`: an edit to the PR file or a new document for its issue stops before the mock merge. Local `HEAD` stays. |
| Check again before fast-forward | `tests/cli.rs:28797`: an edit to the PR file during the mock merge stays. Only the remote tip moves. The result says `Verdict: merged` and gives the pull command. |
| Stop for a change outside `.blt/` | `tests/cli.rs:28555`: untracked `dirty.txt` gives the dirty checkout message. |
| D1: stop before the remote merge | `tests/cli.rs:29003`: a multi-commit `git cherry-pick --no-commit` and a `git am` each stop on a conflict. The test stages only the other issue's file, with no operation head ref. Receive does not call the mock merge. Both tips, the staged blob, and the operation state stay. `Next:` says to finish or stop the operation and retry. |
| D1: stop before the local fast-forward | `tests/cli.rs:29003`: the mock merge starts each operation. Only the remote tip moves. The staged blob and operation state stay. The result says `Verdict: merged`, and `Next:` says to finish or stop the operation before pulling. |
| Keep prior operation and issue checks | `tests/cli.rs:28844`, `28886`, `29131`, `29163`, and `29249`: merge, cherry-pick and revert head refs, orphan documents, and bad new issue files still stop receive. `tests/cli.rs:29334` and `29361`: a late document and valid new issue files stay while `main` moves. |
| README gates | Format, Clippy, and both full test runs passed. See Checks run. |

## Contract notes

None.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  and `git diff --check` passed.
- `cargo test --locked --quiet --test cli loop_receive_` passed:
  33 tests.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`
  passed, with 355 CLI tests each.
- Before the fix, the new test failed on the first case: receive
  merged and moved local `main` during the pending cherry-pick.
- No live GitHub merge was run. Tests use local Git repos and a mock
  `gh`.

## Disputed

None.

## Unrelated problems recorded

B139 and B126 track issue number clashes. No new issue was added.

Worktree: /config/workspace/Billet-b134
Branch: b134-let-receive-run-while-loops-work-on-other-issues
Fingerprint: HEAD af03984758576b0a87bb9485471e83d6d47db9d2 diff 6e76686c6ec1 untracked e69de29bb2d1
