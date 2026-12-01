# Handoff: B42, round 06

## Summary

Archive protects old files and keeps a short record of the work.

## Changes

- D1: Check that each issue is still closed before moving any documents.
- D2: Check the file list and summary bytes after Git hooks. If the check fails, put the old files back and leave HEAD and the real index alone.
- D3: List all code commits in the range that matches the saved proof. Keep the clean handoff fallback.
- D4: Keep notes without an author and keep each choice with its reason. Skip routine notes from crew roles.
- D5: Keep the last result, named decisions, and useful rejected points. Skip old review steps. Keep `git show` commands for the full files.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `crew_archive_refuses_reopened_issue_before_swap`, `tests/cli.rs:11477-11490`: no archive; files, HEAD and index stay the same; issue is open. |
| D2 | `crew_archive_rejects_unstaged_hook_changes_to_archive_files`, `tests/cli.rs:11517-11533`: refuse an added draft, a changed summary, or a broken link. Restore old files and keep HEAD and index. The outside-hook and two-issue retry tests also pass. |
| D3 | `crew_archive_summary_lists_the_proven_integrated_range`, `tests/cli.rs:11606-11611`: exactly the three work commits, with and without a rebase at close. The clean fingerprint test also passes. |
| D4 | `crew_archive_keeps_unlabelled_note`, `tests/cli.rs:11655-11667`: keep the choice and its reason, and omit all 15 routine notes. The labeled note test also passes. |
| D5 | `crew_archive_summary_keeps_choices_and_results_without_round_steps`, `tests/cli.rs:11711-11752`: keep the result, choice, reason and one rejected point. Omit old review steps. Each `git show` command returns the old file bytes. |

## Checks run

- `sh -n crew/bin/crew`: pass.
- `git diff --check -- crew/bin/crew tests/cli.rs`: pass.
- `cargo fmt --all -- --check`: pass.
- `cargo test --locked --test cli crew_archive`: 25 passed.
- `cargo test --locked --lib --test cli`: 11 library tests and 141 CLI tests passed.
- `cargo +1.89 test --locked`: 11 library tests and 141 CLI tests passed; doc tests passed.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b42
Branch: b42-add-archivist
Fingerprint: HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff 7409bf2e6d67 untracked 625834dc505e
