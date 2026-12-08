# Handoff: B134, round 01

## Summary

`receive` takes a pull request while other issues have local changes or run
in linked worktrees. It stops if local changes conflict with the request or
the update to `main`.

## Changes

- Read staged, unstaged and untracked paths in `main`. Allow only issue files
  and documents of other issues, with no path overlap.
- Keep the stop for a live session in `main`, with no known worktree, or for
  the same issue.
- Check local changes again before the fast-forward. If it cannot go on
  after the GitHub merge, keep the merged verdict and the `Next:` line.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Files of another issue do not stop receive | `tests/cli.rs:28633`: with a live session in a linked worktree, `receive` fast-forwards local `main` and keeps the staged claim, the unstaged note and the new handoff. |
| Changes to the pull request issue stop receive | `tests/cli.rs:28723`: a change to the same file or an untracked document of the same issue gives the commit or stash `Next:` line. No merge; local `HEAD` stays. |
| A late conflict stops the local update after the merge | `tests/cli.rs:28771`: the mock GitHub merge succeeds; a local edit added at merge time gives `Verdict: merged` and the fast-forward `Next:` line. Only upstream moves. |
| Other changes still stop receive | `tests/cli.rs:28529`: an untracked `dirty.txt` outside `.blt/` still gives the dirty checkout refusal. |
| README gates | Format and Clippy passed. Both full test runs passed (360 tests each). The 25 receive tests passed again after the last change. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check`: passed.
- `cargo fmt --all -- --check`: passed on the final diff.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`:
  both passed before the final session and Git config checks were tightened.
- `cargo test --locked --quiet --test cli loop_receive_`: 25 passed on the
  final diff. The tests use a mock GitHub merge, not a live pull request.

## Disputed

None.

## Unrelated problems recorded

B139: In a local probe, two issue files with different keys both had number
`B2`. Git fast-forwarded, but `blt check` found the duplicate. B139 tracks
the case where the local issue was added before the run; B126 covers number
changes during the run.

Worktree: /config/workspace/Billet-b134
Branch: b134-let-receive-run-while-loops-work-on-other-issues
Fingerprint: HEAD af03984758576b0a87bb9485471e83d6d47db9d2 diff 6076b6f0a79b untracked e69de29bb2d1
