# Handoff: B42, round 05

## Summary

Fix D1-D7 from round 04. No commit or push.

## Changes

- D1: Check the moved files against Git before replacing them. Keep late edits and removals on failure.
- D2: Run hooks with a private index. Publish only the checked tree. Keep other paths out of the commit and leave their stage state as is.
- D3: Read each ID argument as one ID. Skip repeats after lookup.
- D4: Stop if release lookup or template render fails. An empty release still succeeds.
- D5: Use the saved proof of the accepted change to find the work commit before close. Keep clean handoff commits too.
- D6: Keep the person's notes and notes that state a choice or reason. Drop routine notes. List each rejected point once.
- D7: Check the exact archive commit subject.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `crew_archive_refuses_edit_after_preflight`, `tests/cli.rs:10931-10954`: edit and removal kept; HEAD and index unchanged. |
| D2 | `crew_archive_rejects_commit_with_outside_hook_changes`, `tests/cli.rs:10977-11000`: hook runs, archive stops, and outside edit stays unstaged. `crew_archive_retries_two_issues_after_commit_failure`, `tests/cli.rs:11266-11298`: retry works. |
| D3 | `crew_archive_rejects_newline_in_explicit_id`, `tests/cli.rs:11015-11036`: refusal with no changes. `crew_archive_processes_aliases_once`, `tests/cli.rs:11309-11315`: one archive for both IDs. The two-ID retry also passes. |
| D4 | `crew_archive_reports_release_lookup_failure`, `tests/cli.rs:11050-11060`: error and empty release differ. `crew_archive_refuses_missing_summary_template`, `tests/cli.rs:11088-11101`: no new commit or summary. |
| D5 | `crew_archive_summary_includes_integrated_work_commit`, `tests/cli.rs:11145-11152`: only the work commit. Both fingerprint tests pass (`tests/cli.rs:10798-10867`). |
| D6 | `crew_archive_preserves_decisions_and_reasons`, `tests/cli.rs:11396-11408`: old choice and reason kept, no routine notes or repeat of the rejected point. |
| D7 | `crew_archives_closed_issue_documents`, `tests/cli.rs:10619-10622`: subject is `Archive issue documents`. |

## Checks run

- `sh -n crew/bin/crew`, `cargo fmt --all -- --check`, and `git diff --check -- crew/bin/crew tests/cli.rs`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --lib --test cli` and `cargo +1.89 test --locked`: 11 library and 136 CLI tests pass on each. Test temp files were under `tmp/`, with Git and Billet searches stopped at the test temp root.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b42
Branch: b42-add-archivist
Fingerprint: HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff 90b0924aac0c untracked 625834dc505e
