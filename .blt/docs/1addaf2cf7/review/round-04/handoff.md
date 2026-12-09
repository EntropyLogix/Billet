# Handoff: B116, round 04

## Summary

The closer saves a yes only if the retry stops at the first conflict
shown to the person. If the target or the conflict changes, the closer
stops and needs a new yes.

## Changes

- `--rebase` reads the target commit, the stopped commit, and the
  unmerged index entries before it aborts. It prints a key but does not
  save a yes.
- `--approve-conflict KEY` refuses a moved target before retry. If the
  conflict on the retry does not match the key, it aborts, prints the
  new key, and stops without saving a yes.
- The closer still needs yes for each later fix. It must pass the
  gates after the rebase and merge with `git merge --ff-only` before
  `--finish-conflict` records the patch difference and closes the issue.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 03 D1: first conflict changes | `tests/cli.rs:15441`: the first stop is in `code.txt`. After `main` moves, the old key is refused and no approval is saved. The next stop is in `new.txt`. A key with the new target and the old conflict still fails and leaves a clean worktree at the old tip. The new key lets the closer fix `new.txt`, pass the gates, finish, and write the conflict report. |
| No yes | `tests/cli.rs:14914`: the first stop gives a key and aborts. The branch tip comes back, the worktree is clean, and finish refuses. No approval or report exists, and the issue stays in review. |
| Yes, gates, and report | `tests/cli.rs:14963`: the same stop can save a yes. Finish refuses before a gate pass and before the merge. After the merge it keeps both sides, records both patch ranges and their difference in the registry commit, removes the worktree and branch, and closes the issue. |
| Failed gate | `tests/cli.rs:15117`: a failed gate leaves no saved pass. Finish refuses and a check for an old tip cannot save a pass for a new tip. |
| Round 01 D1: side merge | `tests/cli.rs:15184`: a tip on the side of a merge does not count. Finish refuses without removing the worktree or branch or writing a report. |
| Round 01 D2 and round 02 D2: later stops and cached fixes | `tests/cli.rs:15239`: with two cached fixes and `rerere.autoupdate` on, the first attempt finds a conflict and aborts. The approved retry and the next stop leave unmerged paths and conflict marks. The gate check refuses during the rebase; both fixes reach main after the pass. `loop/roles/closer-branch.md:35-42` says to wait for yes before a later fix not covered by the first yes. |
| Round 02 D1: abort ends the yes | `tests/cli.rs:15340`: an unapproved retry after abort cannot save a gate pass or finish, even after merge. `tests/cli.rs:15388`: a fresh attempt on the same base can save a new approval and finish. |
| Live closer session | Not verified. The tests call the commands that record the yes and the gate pass. They do not use a live reply from a person. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check`: passed.
- `cargo fmt --all -- --check`: passed.
- `cargo test --locked --quiet --test cli loop_closer`: 71 passed.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: passed.
- `cargo test --locked --quiet`: 13 unit and 339 CLI tests passed.
- `cargo +1.89 test --locked --quiet`: 13 unit and 339 CLI tests passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b116
Branch: b116-let-the-closer-finish-after-a-person-approves-a-conflict-fix
Fingerprint: HEAD 41f8118deda4df3b96e73f3a26732f8e8504c777 diff e7d35f8355f8 untracked e69de29bb2d1
