# Handoff: B134, round 04

## Summary

`receive` keeps work on other issues. It also stops for a local
revert and for a new local issue with bad bytes in the index or
worktree.

## Changes

- Check `REVERT_HEAD` with `MERGE_HEAD` and `CHERRY_PICK_HEAD`.
- Check new issue files marked with `git add -N`. For staged
  additions, read the index blob and check it with `blt show` in a
  small temporary registry. Check the worktree file as well.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Keep changes to another issue | `tests/cli.rs:28656`: a linked session stays active, `main` moves, and the staged claim, unstaged note and document stay. |
| Stop for a file or issue the PR changes | `tests/cli.rs:28746`: both an edit to the PR file and a new document for the PR issue stop before the mock merge. Local `HEAD` stays. |
| Check again before fast-forward | `tests/cli.rs:28794`: an edit during the mock merge stays; only the remote tip moves. The result says `Verdict: merged` and gives a pull command. |
| Stop for a change outside `.blt/` | `tests/cli.rs:28552`: untracked `dirty.txt` gives the dirty checkout message. |
| Keep prior round checks | `tests/cli.rs:28841`, `28883`, `29000`, `29032` and `29203`: local merge, local cherry-pick, orphan document and bad untracked issue stop as before; a late document for another issue stays while `main` moves. |
| Round 03 D1: local revert | `tests/cli.rs:28883`: early revert keeps both tips without a mock merge. Late revert moves only the remote tip. Both cases check the staged path, staged bytes, operation head and `Next:`. |
| Round 03 D2: check new issue files | `tests/cli.rs:29118`: a bad closed file marked with `git add -N` and a bad staged open file with valid worktree bytes both stop before the mock merge. A bad staged file made during the mock merge stops the local update only. The file bytes and index state stay. |
| Round 03 D2: keep valid new issues | `tests/cli.rs:29230`: an untracked issue, an issue marked with `git add -N`, and a staged closed issue each keep their bytes, status and index entry while local `main` moves. |
| README gates | Format, Clippy and both full test runs passed. See Checks run. |

## Contract notes

None.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check`, `sh -n loop/bin/loop`
  and `git diff --check` passed.
- `cargo test --locked --quiet --test cli loop_receive_` passed:
  32 tests.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`
  passed, with 354 CLI tests each.
- No live GitHub merge was run. Tests use local Git repos and a
  mock `gh`.

## Disputed

None.

## Unrelated problems recorded

B139 and B126 track issue number clashes. No new issue was added.

Worktree: /config/workspace/Billet-b134
Branch: b134-let-receive-run-while-loops-work-on-other-issues
Fingerprint: HEAD 07f5641b98ba59c76b30c2e5dbdfbfd50edbc146 diff 3bd428ea10e6 untracked e69de29bb2d1
