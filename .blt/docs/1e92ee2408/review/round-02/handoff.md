# Handoff: B112, round 02

## Summary

The closer keeps passed gates for a registry-only merge. It runs them again if the merge drops audited code. In branch mode the commit list starts at the last gate base.

## Changes

- In main mode, check the old and new trees and each new commit against its first parent (an empty tree for a root commit). Ignore `.blt` paths and keep the full commit list.
- In branch mode, print `Commits since the gate base:`. Main mode keeps `Commits since the handoff:`.
- Test a new branch tip on the same base after a pending gate check.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Main moves with only `.blt` changes | `tests/cli.rs:14712` lists the commit, says `Gates: still valid`, and closes without a new gate run. |
| D1: Registry-only merge | `tests/cli.rs:14762` lists both new commits, says `Gates: still valid`, and closes. The side branch forked before the audited code commit. |
| D1: Merge drops audited code | `tests/cli.rs:14785` checks that the old HEAD is the second parent and the merge has no diff from its first parent. The closer says `Gates: run again` even though the handoff diff and untracked files still match. |
| Main moves with other changes | `tests/cli.rs:14819` says `Gates: run again`, lists the commit, and follows the printed steps: a failed sample gate leaves HEAD and review unchanged; a passed gate lets the closer finish. `tests/cli.rs:14845` and `:14872` still ask for gates after a code revert. |
| Main diff, untracked files, or history changed | `tests/cli.rs:14908` and `:14937` refuse each case and write no `Change:` line. |
| Branch gate check and save | `tests/cli.rs:14512` and `:14518` run the same check with the registry at the top and in a subdirectory. The gates stay valid after a registry-only move, run again after a code move, and stay valid on the saved base. `loop/roles/closer-branch.md:12` gives commands with no hashes to copy. |
| D2: Branch tip changed on the same base | `tests/cli.rs:14681` checks that a message-only amend keeps the base but changes the tip; saving without a new check refuses with `were not checked for this code`. In a copy without the tip check, the test failed at `tests/cli.rs:14690` because the save succeeded. |
| D3: Branch and main list labels | `tests/cli.rs:14576` checks the full list after saving gates and moving main: it names the gate base and lists only the new registry commit. `tests/cli.rs:14773` still checks the handoff label in main mode. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: passed 312 tests each before the final shell and README edits. Rust did not change after these runs.
- After the final edits, `sh -n loop/bin/loop` and `git diff --check "$(git merge-base HEAD main)"`: passed. `cargo test --locked --quiet --test cli loop_`: 185 passed with `TMPDIR` under the main checkout, including the B112 cases. The other 5 tests need fixtures outside the main registry; all 5 passed with the default `TMPDIR`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b112
Branch: b112-check-in-blt-loop-if-the-closer-can-go-on-when-main-moved
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff 0bdd65fff064 untracked e69de29bb2d1
