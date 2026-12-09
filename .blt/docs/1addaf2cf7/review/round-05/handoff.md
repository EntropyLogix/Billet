# Handoff: B116, round 05

## Summary

A retry that finds no matching conflict does not save a yes. If Git
finishes the rebase on its own, the tool restores the old branch tip,
index and files before it refuses.

## Changes

- On a retry, Git may not move other refs. If the rebase ends without a
  stop, the tool runs `git reset --keep` to restore the saved tip. If
  Git stops without a key and leaves a rebase in progress, the tool
  aborts it. Neither path saves a yes.
- A matching stop still saves the yes and leaves the rebase in progress.
  A changed target or conflict still needs a new yes.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 04 D1: retry ends without a conflict | `tests/cli.rs:15441-15473`: after the first stop, `merge.default=union` lets Git finish. The retry refuses and asks for a new yes. The two branch refs, main tip, index and file do not change. The worktree is clean and no approval or report is saved. The test failed before the fix, when Git moved both branch refs, and passed after it. |
| Round 03 D1: moved target, wrong stop and matching key | `tests/cli.rs:15477-15546`: the old target is refused. A wrong key on the new target also fails, gives the new key and leaves the branch clean at the old tip. The matching key lets the closer fix the conflict, save a gate pass, merge and finish. |
| No yes | `tests/cli.rs:14914-14958`: the first stop gives a key and aborts. The branch and index are restored. Finish refuses; no approval or report is made. |
| Yes, gates and report | `tests/cli.rs:14963-15112`: the same stop saves a yes. Finish refuses before a gate pass and before the merge. The final merge keeps both sides. The report records both patch ranges and their difference. Finish removes the worktree and branch and closes the issue. |
| Failed gate | `tests/cli.rs:15117-15179`: a failed gate leaves no saved pass and finish refuses. The gate check for an old tip cannot save a pass for a new tip. |
| Round 01 D1: side merge | `tests/cli.rs:15184-15234`: a tip on the side of a merge does not count. Finish refuses without removing the worktree or branch or writing a report. |
| Round 01 D2 and round 02 D2: later stops and cached fixes | `tests/cli.rs:15239-15335`: cached fixes do not hide either conflict. The gate check refuses during the rebase. Both fixes reach main after the pass. `loop/roles/closer-branch.md:35-42` says to wait for yes before a later fix not covered by the first yes. |
| Round 02 D1: abort ends the yes | `tests/cli.rs:15340-15436`: an unapproved retry after abort cannot save a gate pass or finish. A new attempt with a fresh yes on the same base can finish. |
| Failed retry with a rebase in progress but no conflict key | `loop/bin/loop:2256-2276`: checked by reading the code. No separate test starts a rebase that fails in this state. |
| Live closer session | Not verified. Tests call the commands that save the yes and the gate pass, not a live reply from a person. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check`: passed.
- `cargo fmt --all -- --check`: passed.
- `cargo test --locked --quiet --test cli loop_closer_conflict_retry_restores_branch_when_git_finds_no_conflict`: failed before the fix; passed after it.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: passed.
- `cargo test --locked --quiet`: 13 unit and 340 CLI tests passed.
- `cargo +1.89 test --locked --quiet`: 13 unit and 340 CLI tests passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b116
Branch: b116-let-the-closer-finish-after-a-person-approves-a-conflict-fix
Fingerprint: HEAD e801d386934dd53973c670ea1e064a3b7e2cc282 diff db3d8bdbf022 untracked e69de29bb2d1
