# Handoff: B42, round 04

## Summary

Archive checks the saved documents before it writes. A failed commit
restores the old documents and index, so the same command can run again.

## Changes

- D1: Compare file bytes, modes, and paths to Git. Refuse changes that Git status hides.
- D2: Refuse links in the document directory path or at the summary path.
- D3: Prepare all summaries first. Restore the old files and index on failure. Report success only after the commit.
- D4: Resolve issue names and queue each issue once.
- D5: List the commit from a clean handoff fingerprint. Do not count later commits or use the base of a handoff with unsaved work.
- D6: Keep decisions and reasons from notes and review files, and facts from design and architecture. List each rejected point once.
- D7: Quote each `git show` argument and use paths from the Git root. Link to old summaries too.
- D8: Test both archive forms, the scope of the commit, the staged file, and the archive step in `flow`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `crew_archive_refuses_assume_unchanged_edit`, `tests/cli.rs:10892-10901`: Git status is empty; archive refuses and leaves the edit and HEAD. The ignored-file and deleted-directory tests also pass. |
| D2 | `crew_archive_refuses_linked_document_outputs`, `tests/cli.rs:10932-10952`: both links are refused; targets, documents, index and HEAD stay the same. |
| D3 | `crew_archive_retries_two_issues_after_commit_failure`, `tests/cli.rs:10981-11023`: a failed hook leaves both issues to do, with old bytes and index restored. The retry adds one commit and keeps the outside file staged. |
| D4 | `crew_archive_processes_aliases_once`, `tests/cli.rs:11034-11055`: two names for the same issue give one result, and `git show` gives the saved bytes. |
| D5 | `crew_archive_summary_includes_fingerprint_commit`, `tests/cli.rs:10834-10837`, keeps the work commit and omits the unrelated commit. `crew_archive_omits_fingerprint_base_for_uncommitted_work`, `tests/cli.rs:10858-10860`, omits the base of a dirty handoff. |
| D6 | `crew_archive_preserves_decisions_and_reasons`, `tests/cli.rs:11109-11123`: the late note, its reason, round decision, design, and architecture facts remain; the rejected row occurs once. |
| D7 | `crew_archive_links_to_full_documents_from_nested_registry`, `tests/cli.rs:11146-11167`: the printed commands give the old bytes for a name with spaces and a quote and for both old summaries. |
| D8 | `crew_archive_retries_two_issues_after_commit_failure`, `tests/cli.rs:10999-11024`, covers two explicit IDs. `crew_archives_closed_issue_documents`, `tests/cli.rs:10580-10648`, covers the release filter, one commit, the staged file, `Read:` and `blt check`. `crew_review_loop`, `tests/cli.rs:7356-7358`, checks the step in `flow`. |

## Checks run

- `sh -n crew/bin/crew` and `git diff --check`: passed.
- `cargo fmt --all -- --check`: passed.
- `cargo test --locked --test cli crew_archiv`: 14 passed.
- `cargo test --locked --lib --test cli`: passed.
- `cargo +1.89 test --locked`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.

## Disputed

None.

## Unrelated problems recorded

None. The worktree already had edits from other work. This round changed
only the archive code and its tests, and kept those edits as they were.

Worktree: /config/workspace/Billet-b42
Branch: b42-add-archivist
Fingerprint: HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff 8a3245aaaf1c untracked 625834dc505e
