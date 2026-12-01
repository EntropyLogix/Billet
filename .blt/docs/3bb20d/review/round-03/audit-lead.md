# Audit: B42, round 03 (lead)

## Verdict

changes needed

## Code state

Crew reports a match: `HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff 70df1d40a70b untracked 625834dc505e`.

## Findings

### lead-1 (P1) Archive can delete an uncommitted edit

- Where: `crew/bin/crew:1260-1265`, `1415`.
- Problem: Git status omits a tracked file marked `assume-unchanged`. Archive deletes the file and commits the removal even when the edit is not in Git.
- Reproduce: In a test repo, commit `old.md` under a closed issue's documents. Mark it `git update-index --assume-unchanged`, then edit it. The archive status check returns no paths. `archive ID` exits 0, removes `old.md`, and moves HEAD. The new text was never committed.
- Expected: Refuse before any write when Git hides a document edit or cannot prove that its contents match the saved copy.

### lead-2 (P1) Archive can write outside the issue's documents

- Where: `crew/bin/crew:1244-1247`, `1354`, `1412-1415`.
- Problem: Archive follows a symbolic link when it opens the output file. A clean Git status does not make the target part of the issue.
- Reproduce: In a test repo, commit `old.md` and a `summary.md` link to a file outside the issue's directory. Archive exits 0, changes the target file, and commits only the removal of `old.md`. With a link at the issue directory instead, archive creates a summary outside it before it exits 2.
- Expected: Refuse unsafe document or output paths before writing. Leave both the target and the issue documents unchanged.

### lead-3 (P1) A failed archive commit cannot be retried

- Where: `crew/bin/crew:1363-1367`, `1409-1431`.
- Problem: Archive says issues are done before it commits. When the commit fails, a new run treats the uncommitted summaries as archived and skips them.
- Reproduce: Commit documents for two closed issues in a test repo. Run `archive ID1 ID2` with a pre-commit check that exits 1. Both issues print `archived`, but the run exits 2. Remove the failing check and run the same command. It exits 0 with `already archived` for both; HEAD is unchanged and all archive changes are still staged.
- Expected: Report which issues are done and which still need work. After the cause is fixed, the same command finishes the archive in one commit. Do not call uncommitted issues done.

### lead-4 (P2) The same issue is archived twice in one run

- Where: `crew/bin/crew:1357-1371`, `1395-1419`.
- Problem: The queue can contain the same issue twice. The second pass overwrites the summary after the source documents are gone.
- Reproduce: Commit `old.md` for `B1` and run `archive B1 1`. The output says `B1: archived` twice. The final summary says `No older documents were present.` and has no link to `old.md`.
- Expected: Process each canonical issue ID once and keep the history links.

### lead-5 (P2) The summary lists unrelated work commits

- Where: `crew/bin/crew:1296-1306`; `tests/cli.rs:10737-10772`.
- Problem: The summary treats commits after the handoff fingerprint as work on the issue even when they belong to something else.
- Reproduce: Commit the issue work, save its hash in the handoff, and commit the documents. Make a later commit that changes only `unrelated.txt`. Run archive. Both hashes are under `## Commits`.
- Expected: Keep the issue's work commit and omit the unrelated commit. Test both cases in the same summary.

### lead-6 (P2) The archive copies old text but can miss the person's decision

- Where: `crew/bin/crew:1274-1293`, `1324-1338`.
- Problem: A fixed first-lines cut can hide the latest decision and its reason. The same rejected point is also copied into two sections.
- Reproduce: Add 45 one-line log notes and then `Use mail only because this site has no printer.` Close and archive the issue. The summary copies the first 40 log notes and omits the decision. In a second test with a round decision, a rejected point appeared under both `Decisions` and `Rejected points`.
- Expected: Keep the decision and its reason in a short summary. Keep each useful rejected point once. Tests must check source facts, not just section or file names.

### lead-7 (P2) Some history commands are missing or do not work

- Where: `crew/bin/crew:1341-1353`; `tests/cli.rs:10563-10565`.
- Problem: Archive skips every file named `summary.md` when it lists old documents, not just its new output. It also uses paths relative to the registry and does not quote paths with spaces.
- Reproduce: Archive a committed `nested/summary.md`: the file is gone and no command names it. Archive `first draft.md`: the printed command exits 128; a quoted object argument shows the old text. With the registry at `registry/.blt`, the printed path `.blt/docs/KEY/decision.md` exits 128, but `registry/.blt/docs/KEY/decision.md` shows the old text.
- Expected: Every removed document has a working history command with the correct Git path. A test must run the commands and check the restored text.

### lead-8 (P2) Tests miss archive selection, isolation, and the release step

- Where: `tests/cli.rs:10442-10592`.
- Problem: The release fixture has only one closed issue and only an untracked file outside the archive. The crew tests pass if archive takes just the first explicit ID, ignores the release filter, includes staged outside work, or drops the archive step from the loop.
- Reproduce: Run `cargo test --test cli crew_` for M1, M5, M8, and M8b below. All four runs pass 54 tests.
- Expected: Test two explicit IDs, release selection with an issue in another release, a staged outside file, one archive commit, and the archive step in `blt-crew flow`.

## Verified claims

- Round 02 D1: `cargo test --test cli crew_archive_refuses_ignored_document_changes -- --nocapture` and `cargo test --test cli crew_archive_refuses_deleted_document_directory -- --nocapture` pass. `tests/cli.rs:10700-10707` and `10726-10732` check refusal and unchanged HEAD. The first keeps both documents; the second leaves no summary. See lead-1 for an edit not covered by these cases.
- Round 02 D2: `cargo test --test cli crew_archive_summary_includes_fingerprint_commit -- --nocapture` passes. `tests/cli.rs:10765-10772` checks the hash for the generic work commit. The assertion scans the whole summary; the hash is written under `Commits` by `crew/bin/crew:1302-1304`, `1339-1340`. See lead-5 for the extra wrong hash.
- `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets` (11 library, 123 CLI), and `cargo +1.89 test --locked` pass. `blt check` in the main checkout reports `registry is clean`.
- A test repo run with two closed issues in `R1`, one closed issue in `R2`, and one open issue archived only the `R1` pair. Git made one `Archive issue documents` commit. It changed only the two requested document directories and left an unrelated staged file staged. `blt check` accepted the summaries.
- A test repo run with two explicit IDs refused before any write when the second issue had dirty documents. When both were clean, the same call archived both in one commit. `crew/bin/crew:1409-1431` has no push step.
- `crew/SKILL.md` lists both archive forms and forbids starting the role without a person. The worktree's `crew/bin/crew flow` prints the optional archive step after release, from `crew/README.md:24`. `crew/bin/crew:402` adds the archive summary to role reading lists; `1458-1461` prints it in status.

Mutants ran in a scratch copy; `cargo test --test cli crew_` passed 54 tests before mutation. Each run changed one behavior:

| Contract | Mutant | Result |
| --- | --- | --- |
| 1 | M1: take only the first explicit ID | Survived; lead-8 |
| 2 | M2: refuse proposals only, not other non-closed issues | Killed by `crew_archive_refuses_open_and_dirty_documents` |
| 2 | M2b: never skip an archived issue | Killed by `crew_archives_closed_issue_documents` |
| 2 | M2c: omit ignored files from the status check | Killed by `crew_archive_refuses_ignored_document_changes` |
| 2 | M2d: skip the check if the directory is absent | Killed by `crew_archive_refuses_deleted_document_directory` |
| 2 | M2e: accept a document commit not on upstream | Killed by `crew_archive_refuses_documents_missing_from_upstream` |
| 3 | M3a: omit the decision, design, and architecture sources | Survived; lead-6 |
| 3 | M3b: omit the work commit from the fingerprint | Killed by `crew_archive_summary_includes_fingerprint_commit` |
| 4 | M4: list old files instead of removing them | Killed by `crew_archives_closed_issue_documents` |
| 5 | M5: commit all staged files instead of archive paths only | Survived; lead-8 |
| 6 | M6: print `Closed: yes` instead of `Archived: yes` | Killed by `crew_archives_closed_issue_documents` |
| 7 | M7: return success when the commit fails | Survived; lead-3 |
| 8 | M8: drop the archive step from the crew loop | Survived; lead-8 |
| 8 | M8b: omit the release filter | Survived; lead-8 |

## Not verified

- Did not test two archive processes writing the same issue at once or a process killed during a write.
