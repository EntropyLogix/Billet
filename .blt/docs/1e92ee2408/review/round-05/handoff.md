# Handoff: B112, round 05

## Summary

In the main checkout, finish stops when the checked files change, even if HEAD does not move. The accepted code commit and later `.blt` commits alone do not make the gates due.

## Changes

- Save a hash of the checked files outside `.blt` with the gate base. Check it when saving a pass and before finish. Use a separate index so other work stays out of the commit.
- Find the single accepted code commit even when the proof ends at a later registry commit. Check all other new commits and keep the full commit list.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 04 D1: check the saved file state | `tests/cli.rs:14958` saves a real gate pass, changes a tracked file outside the patch without moving HEAD, and sees the same gate fail. The original finish command refuses; HEAD and the issue stay unchanged. A fresh pass for different file content lets it close. The file stays out of the closer commit, and its staged and unstaged content stay as they were. |
| Round 04 D2: accepted commit and a later registry commit | `tests/cli.rs:15023` runs the original finish command after the patch and a registry commit, both with the audit pass and with a new saved pass. Both close. With a later code commit, finish names the registry and code commits, refuses, and leaves HEAD and the issue unchanged. |
| Main moves only in `.blt` and names the new commits | `tests/cli.rs:14751` and `:14801` check valid gates and the commit list after a registry commit and a registry merge. `:15076` checks a registry commit after the closer starts. |
| Main moves with code changes, or changes again before finish | `tests/cli.rs:14858` and `:15347` require gates and close after a pass, with the accepted commit before or after the gate run. `:14887` checks a late code commit, a failed gate, a refused stale save, and finish after a fresh pass. |
| Changed diff, changed untracked files, or a HEAD outside the old history | `tests/cli.rs:15164` and `:15193` check that the closer refuses and does not write a `Change:` line. |
| Main merge and revert checks | `tests/cli.rs:14824` requires gates when a merge drops code. `:15098` and `:15125` require gates for a code change and its revert. |
| Branch mode checks and saves the base | `tests/cli.rs:14524` checks code and registry moves, the commit list, and the new base after a pass. `:14635` checks a submodule entry change that Git config hides. `:14673` refuses a stale save after the tip changes. `loop/roles/closer-branch.md:12-21` gives commands with no hashes to copy. |

## Contract notes

None.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check`, `sh -n loop/bin/loop`, and `git diff --check "$(git merge-base main HEAD)"` passed.
- With `TMPDIR` unset, `cargo test --locked --quiet --lib --test cli` and `cargo +1.89 test --locked --quiet` each passed 13 library tests and 304 CLI tests.
- `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b112
Branch: b112-check-in-blt-loop-if-the-closer-can-go-on-when-main-moved
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff f381fd532fca untracked e69de29bb2d1
