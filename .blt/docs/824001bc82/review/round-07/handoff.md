# Handoff: B134, round 07

## Summary

`receive` now detects incoming files inside a local nested Git checkout.

## Changes

- Drop the final `/` from local Git status paths for overlap checks.
  Keep the issue keys from the PR diff only.
- Test a nested checkout present at the start or made during the
  mock merge. In both cases the outer repo ignores the local draft.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: Stop before the remote merge | `tests/cli.rs:28913-28944` checks that the draft stays, the mock merge is not called, neither tip moves, and `Next:` gives the retry step. |
| D1: Stop before the local fast-forward | `tests/cli.rs:28913-28950` checks that the draft and local tip stay, only the remote tip moves, and `Verdict: merged` and `Next:` give the result and pull step. |
| D1: Reproduce the loss without the fix | With only the new tests in place, `cargo test --locked --quiet --test cli loop_receive_checks_nested_checkout_` failed both tests. In each case the draft bytes had been replaced by the upstream bytes. Both tests passed with the fix. |
| Keep local work for another issue | `tests/cli.rs:28666` checks both tips, the staged claim, the unstaged note, and the new document. The test at `tests/cli.rs:28756` still checks that only PR paths set issue keys and that upstream path conflicts stop receive. |
| Stop for a local change to a PR file or its issue | `tests/cli.rs:28955` checks the early stop without the mock merge. `tests/cli.rs:29003` checks the late stop, both tips, and `Next:`. |
| Stop for a local change outside `.blt/` | `tests/cli.rs:28562` checks refusal with `dirty.txt`. |
| README gates | Format, Clippy, and both full test runs passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  and `git diff --check` passed.
- `cargo test --locked --quiet --test cli loop_receive_` passed 36 tests.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each passed 13 library and
  358 CLI tests.
- The tests use mock `gh` and local Git repos. No live GitHub merge ran.

## Disputed

None.

## Unrelated problems recorded

B139 and B126 track issue number clashes. No new issue was added.

Worktree: /config/workspace/Billet-b134
Branch: b134-let-receive-run-while-loops-work-on-other-issues
Fingerprint: HEAD 07f5641b98ba59c76b30c2e5dbdfbfd50edbc146 diff bc1353ba27ed untracked e69de29bb2d1
