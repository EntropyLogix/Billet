# Handoff: B134, round 02

## Summary

`receive` keeps local work on other issues. It stops for a local merge in
progress or a changed document with no local issue.

## Changes

- Check for a local merge in preflight, just before the GitHub merge,
  and before the local fast-forward. Say to finish or stop it.
- Look up each changed document's issue key in the local registry.
  Keep the same checks for overlapping paths and changes to the PR issue.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Keep changes to other issues | `tests/cli.rs:28633`: `receive` fast-forwards `main` with another issue's linked session running. It keeps the staged claim, unstaged note and new document. |
| Stop for a file or issue the PR changes | `tests/cli.rs:28723`: both an edit to the PR file and a new document for its issue stop before the mock merge. Local `HEAD` stays put. |
| Check for conflicts again before fast-forward | `tests/cli.rs:28771`: a local edit at mock merge time stops the local update. Only origin moves; the edit, `Verdict: merged` and the fast-forward `Next:` line remain. |
| Stop for changes outside `.blt/` | `tests/cli.rs:28529`: an untracked `dirty.txt` stops `receive` with the dirty checkout message. |
| D1: Stop for a local merge | `tests/cli.rs:28818`: a pending merge that stages only another issue's file gives a finish or stop `Next:` line. The mock merge is not called. Local `HEAD`, `MERGE_HEAD`, the staged path and the mock origin tip stay put. |
| D2: Check the local issue for a document | `tests/cli.rs:28860`: an orphan document stops `receive` before the mock merge. `tests/cli.rs:28892`: a new document for another issue appears at mock merge time, stays in place and does not stop the fast-forward. |
| README gates | Format and Clippy passed. Both full test runs passed (363 tests each). |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check`: passed.
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: passed.
- `cargo test --locked --quiet --test cli loop_receive_`: 28 passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`:
  363 passed each. The tests use a mock, not a live GitHub merge.

## Disputed

None.

## Unrelated problems recorded

B139 and B126 still track number clashes, as noted in round 01.

Worktree: /config/workspace/Billet-b134
Branch: b134-let-receive-run-while-loops-work-on-other-issues
Fingerprint: HEAD af03984758576b0a87bb9485471e83d6d47db9d2 diff beb7548748fb untracked e69de29bb2d1
