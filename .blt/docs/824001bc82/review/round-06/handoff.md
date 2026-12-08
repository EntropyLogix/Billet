# Handoff: B134, round 06

## Summary

`receive` takes issue keys from the pull request diff only. It
still stops if a local path overlaps a path in the pull request or
in the local fast-forward.

## Changes

- Check pull request paths and fast-forward paths as separate lists.
- Test a conflict on the last cherry-pick, a revert without a head
  ref, and a local operation that starts during the CI checks.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: Keep other issue work when local `main` is behind | `tests/cli.rs:28771-28828`: only `origin/main` adds the other issue's document. The PR merges, both tips move, and the local note stays. |
| D1: Stop for an upstream path conflict | `tests/cli.rs:28795-28850`: a local file at the upstream document's path stops the remote merge. If it appears during the mock merge, only the remote tip moves and `Next:` gives the pull command. The local bytes stay in both cases. |
| Keep local work on another issue | `tests/cli.rs:28663`: local `main` moves with a linked session, staged claim, unstaged note, and new document for another issue. |
| Stop for local edits to the PR file or issue | `tests/cli.rs:28858`: a local edit of the PR file or a new document for its issue stops the merge. `tests/cli.rs:28906`: a late edit of the PR file stops the local fast-forward and gives the pull command. |
| Stop for a path outside `.blt/` | `tests/cli.rs:28559`: `dirty.txt` still stops receive. |
| D2: Last pick and revert with no head ref | `tests/cli.rs:29124-29141`, `29194-29259`: the last pick leaves one line in `sequencer/todo`; the revert has `todo` but no `REVERT_HEAD`. The mock merge is not called in the early cases. Only the remote tip moves in the late cases. The staged blob and pending state stay, and `Next:` names the operation. |
| D3: Local operation starts during CI checks | `tests/cli.rs:26902-26906`, `29212-29259`: the check-runs reply starts the last pick. Receive does not call the mock merge; both tips, the staged blob, and the pending state stay. The verdict is `not merged` and `Next:` says to finish or stop the cherry-pick and retry. |
| README gates | Format, Clippy, and both full test runs passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  and `git diff --check` passed.
- `cargo test --locked --quiet --test cli loop_receive_` passed 34 tests.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`
  each passed 13 library and 356 CLI tests.
- D3 probe: In a copy, remove only the operation check just before
  `gh pr merge`. The headless operation test fails at `tests/cli.rs:29228`:
  the mock merge is called in `last-pick during-ci`. Git status in the
  worktree did not change.
- No live GitHub merge was run. The tests use local Git repos and
  mock `gh`.

## Disputed

None.

## Unrelated problems recorded

B139 and B126 track issue number clashes. No new issue was added.

Worktree: /config/workspace/Billet-b134
Branch: b134-let-receive-run-while-loops-work-on-other-issues
Fingerprint: HEAD af03984758576b0a87bb9485471e83d6d47db9d2 diff e6b57b95ee7b untracked e69de29bb2d1
