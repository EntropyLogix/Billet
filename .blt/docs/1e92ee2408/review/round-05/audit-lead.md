# Audit: B112, round 05 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff f381fd532fca untracked e69de29bb2d1`. The audit used the diff from that base and the worktree changes. Probes and mutants ran in copies; `git status` showed no new worktree changes.

## Findings

### lead-1 (P1) A saved gate pass can cover file bytes the gates did not check

- Where: `loop/bin/loop:1395-1401,1554-1560,1578-1580,1872-1885`.
- Problem: The snapshot hashes the Git tree from `git add`, not the bytes the gates read. Git can map two different file contents to the same blob. Both `--gates-passed` and `--finish` can then accept a stale result.
- Reproduce: In a test repo with the accepted code already committed, add and commit `gate-input.txt` with `good\n` and the rule `gate-input.txt text eol=lf` in `.gitattributes` after the handoff. Start the closer and pass a gate that checks for exactly `good\n`. Write `good\r\n` to that file, without changing HEAD. The same gate fails and `git diff HEAD -- gate-input.txt` is empty. If the edit is before `--gates-passed`, it prints `Gates: saved`. If the edit is after saving a pass, the original `--finish` closes the issue.
- Expected: The edit makes `--gates-passed` and `--finish` refuse in their respective cases, with HEAD unchanged and the issue still in review. A fresh pass for the files the gates read lets finish go on.

## Verified claims

| Point | Evidence |
| --- | --- |
| Main registry moves and the commit list | `tests/cli.rs:14751,14801,15076` check the report and close with no new gate pass. The tests caught mutants that count registry files or diff a merge against its other parent. |
| Main code moves, stale finish, merges, and reverts | `tests/cli.rs:14824,14858,14887,15098,15125,15347` check gate requests, a failed check, stale save and finish, and close after a pass. Tests caught mutants that skip the finish check, compare only the end trees, or skip the end tree check. |
| Changed diff, changed untracked files, and old HEAD outside the history | `tests/cli.rs:15164,15193` check refusal and no `Change:` line. Each of the three mutants that weakens a match check was caught. |
| Round 04 D1: checked files and the index | `tests/cli.rs:14958` checks an ordinary tracked edit after the pass, its refusal, a new pass, and the separate staged and worktree contents. The test caught a mutant that skips the saved snapshot check. A probe with an ordinary tracked edit before saving also refused. The line-ending probe found `lead-1`. |
| Round 04 D2: accepted commit and registry commits | `tests/cli.rs:15023` closes with and without a saved pass after the accepted commit and a registry commit. A later code commit makes finish refuse and name both later commits. The test caught a mutant that counts the accepted commit as new code. |
| Branch gate check and base save | `tests/cli.rs:14524,14635,14673` check the gate base, registry-only and code moves, submodule entry changes, and a stale pass. Tests caught mutants that count registry files, skip code moves, keep the old base, hide the submodule change, or ignore the checked tip. `loop/roles/closer-branch.md:12-21` gives commands, with no hash to copy. The role text did not need a mutant. |
| Gates | `cargo fmt --all -- --check`, `sh -n loop/bin/loop`, `git diff --check "$(git merge-base main HEAD)"`, and `cargo clippy --locked --quiet --all-targets -- -D warnings` passed. With default `TMPDIR`, `cargo test --locked --quiet --lib --test cli` and `cargo +1.89 test --locked --quiet` each passed 13 library and 304 CLI tests. |

All 15 mutants failed their tests. There were no `Contract notes:` IDs at audit start.

A separate probe found that both the base and this round can close after the accepted commit is reverted without restoring the patch. This is a gap in the old check for accepted code on `main`, not in the gate check of B112. The probe used the same code, commit, and revert on both versions.

## Not verified

None.
