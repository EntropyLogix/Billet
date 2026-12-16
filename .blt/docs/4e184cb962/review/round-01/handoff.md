# Handoff: B158, round 01

## Summary

A person can accept a round without audit or start a new round for code changed after acceptance. The issue stays in review.

## Changes

- Add `blt-loop accept ID --reason TEXT [--no-audit]` and record the round and note in the registry.
- List changed paths against the saved tree. If there is no saved tree, send the full change to the lead.
- Let close use the new handoff with commits already on the branch. Update the two close refusals and the role texts.
- Warn about untracked paths in `fingerprint` without changing stdout or the exit code.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Accept refusals | `tests/cli.rs:41065` checks exit 2, `Next:`, and no change to the registry files or Git state. It covers bad reasons, a running lead or extra audit, missing handoff or worktree, wrong status or verdict, no decision without `--no-audit`, equal fingerprints, and Git operations in progress. |
| Accept without audit | `tests/cli.rs:41292` checks the exact decision, note, review status, `status` and `report`, and runs close. |
| New round without a saved tree | `tests/cli.rs:41337` checks the full-change rule, the old round, the new handoff and note, review status, `status`, `report`, and the lead prompt. It also checks `accepted with notes` as input. |
| New round with a saved tree | `tests/cli.rs:41528` and `tests/cli.rs:41566` test both paths after a partial commit. After removing `node_modules`, close still refuses. Accept records `D node_modules`. Close skips the code commit step, then closes the issue with the real code commit on main. |
| Changed path list | `tests/cli.rs:41605` checks A, M and D, an untracked symlink, and a staged file that Git ignores. Accept leaves the worktree and index as they were. Close then puts the files on main. |
| Fingerprint warning | `tests/cli.rs:41758` checks clean and ignored paths, an untracked file, a symlink not matched by `dir/`, the limit of 10, and the old stdout and exit code. |
| Help and role text | The usage and loop snapshots check the new command, the role rules, and both close `Next:` lines. The developer and lead word limits grew only to cover the new rules. |

## Contract notes

No numbered notes. The person chose to start development before design or architecture review.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: pass. Each run passes 579 tests; one test is ignored.
- `git diff --check`: pass. `git status --short` shows only B158 work. The new `src/loop/accept.rs` is part of the handoff.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b158
Branch: b158-let-a-person-accept-a-round-with-blt-loop-accept
Fingerprint: HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff 866102fe6762 untracked d4539c0cbcd9
