# Handoff: B134, round 03

## Summary

`receive` keeps local work on other issues. It stops for a local
cherry-pick and for a new local issue file that `blt` cannot read.

## Changes

- Check `CHERRY_PICK_HEAD` at each local merge check. Say to finish or
  stop the cherry-pick before retrying or pulling.
- Use `blt show` to check new open and closed issue files as well as
  documents. Check untracked and staged additions.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Keep changes to another issue | `tests/cli.rs:28643`: local `main` fast-forwards with another issue's linked session running. The staged claim, unstaged note and new document stay. |
| Stop for a file or issue the PR changes | `tests/cli.rs:28733`: an edit to a PR file and a new document for the PR issue each stop before the mock merge and leave local `HEAD` in place. |
| Check again before fast-forward | `tests/cli.rs:28781`: a local edit made during the mock merge stays in place. Only the remote tip moves. The result gives `Verdict: merged` and a pull command. |
| Stop for changes outside `.blt/` | `tests/cli.rs:28539`: untracked `dirty.txt` stops receive with the dirty checkout message. |
| Round 01 D1: local merge | `tests/cli.rs:28828`: receive does not call the mock merge. Both tips, `MERGE_HEAD` and the staged path stay. `Next:` says to finish or stop the merge. |
| Round 01 D2: local documents | `tests/cli.rs:28983`: an orphan document stops receive and stays in place. `tests/cli.rs:29101`: a late document for another issue stays and local `main` fast-forwards. |
| Round 02 D1: local cherry-pick | `tests/cli.rs:28870`: a resolved cherry-pick on `main` keeps both tips, `CHERRY_PICK_HEAD` and the staged file; no mock merge runs. When the mock merge starts the cherry-pick, only the remote tip moves and `Verdict: merged` stays. Both `Next:` lines say to finish or stop the cherry-pick. |
| Round 02 D2: new local issue files | `tests/cli.rs:29015`: an untracked malformed issue stops receive before the mock merge; both tips and the file stay. If it appears during the mock merge, only the remote tip moves. `tests/cli.rs:29128`: a file from `blt add` stays untracked with the same bytes as local `main` fast-forwards. |
| README gates | Format, Clippy and both full test runs passed. See Checks run. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check`: passed.
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`:
  passed, with 353 CLI tests each.
- No live GitHub merge was tested. Tests use local Git repositories.

## Disputed

None.

## Unrelated problems recorded

B139 and B126 track issue number clashes. No new issue was added.

Worktree: /config/workspace/Billet-b134
Branch: b134-let-receive-run-while-loops-work-on-other-issues
Fingerprint: HEAD af03984758576b0a87bb9485471e83d6d47db9d2 diff fa5e1fc0e56b untracked e69de29bb2d1
