# Decision: B42, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Protect edits that Git status hides

- Change: Check that the documents on disk match the saved copy before writing or removing files. If Git hides a path and the check cannot prove a match, refuse.
- Where: `archive_check_documents` in `crew/bin/crew`; CLI archive tests in `tests/cli.rs`.
- Done when: An edit to a tracked file marked `assume-unchanged` is still on disk, HEAD is unchanged, and archive refuses before it writes. The ignored-file and deleted-directory tests still pass.

### D2 (P1) Keep archive writes inside the issue directory

- Change: Reject links in paths that archive will use as directories or as the summary output. Validate them before any write.
- Where: `archive_is_archived`, archive preflight, and the output path in `crew/bin/crew`.
- Done when: Tests put a link at the issue directory and at `summary.md`. Both runs refuse before changing the target, documents, index, or HEAD.

### D3 (P1) Make a failed archive commit safe to retry

- Change: If the archive commit fails, restore the document paths and their index entries to their state before the run. Keep other staged files unchanged. Say which issues are done only after the commit succeeds; a failure must say what is left.
- Where: `role_archive` in `crew/bin/crew`; CLI archive tests.
- Done when: A test with two issues and a pre-commit check that fails sees an error, no issue reported done, unchanged HEAD, and the old documents. After the check stops failing, the same command archives both issues in one commit. The test fails if a failed commit returns success.

### D4 (P2) Process each issue once

- Change: Remove duplicate issues from the archive queue after resolving IDs.
- Where: `archive_one` and `role_archive` in `crew/bin/crew`.
- Done when: `archive B1 1` with a saved `old.md` archives `B1` once and keeps a working history link to `old.md`.

### D5 (P2) List only the issue's work commits

- Change: Keep work commits known to belong to the issue. Do not treat every commit after the handoff as work on the issue.
- Where: `archive_commits` in `crew/bin/crew`; `crew_archive_summary_includes_fingerprint_commit` in `tests/cli.rs`.
- Done when: A test puts the generic work commit in the handoff and adds an unrelated code commit after it. `## Commits` contains the work commit and omits the unrelated one.

### D6 (P2) Keep decisions and reasons in the short summary

- Change: Keep the person's decisions and reasons from notes and decisions, plus relevant facts from design and architecture. Do not keep the first lines of old text at the cost of a later decision. List a useful rejected point once.
- Where: `archive_section`, `archive_source`, and `archive_summary` in `crew/bin/crew`.
- Done when: A test with many prior log notes still finds the later decision and its reason. It also finds facts from a round decision, design, and architecture, and sees the rejected point once. The test fails if archive omits those source documents.

### D7 (P2) Give working commands for old documents

- Change: Use Git-root-relative paths and quote the whole Git object argument. Include removed files named `summary.md` in nested directories.
- Where: `Full documents` output in `archive_summary` in `crew/bin/crew`; CLI archive tests.
- Done when: A test with a registry below the Git root runs the printed commands for a file name with spaces and for `nested/summary.md`. Each command returns the saved bytes.

### D8 (P2) Test selection, commit scope, and the release step

- Change: Add tests that distinguish the supported archive forms, verify one archive commit, and protect the archive step in the loop.
- Where: `tests/cli.rs`, including `crew_archives_closed_issue_documents`.
- Done when: Tests fail if archive takes only the first explicit ID, omits the release filter, commits a staged outside file, or drops the archive step from `blt-crew flow`. A release test keeps the open issue and the issue from another release unchanged. The staged file stays staged. The archive paths form one commit, `status` lists the summary under `Read:`, and `blt check` passes.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All eight findings are within the approved contract. |

## Decided by the person

No decision was needed. These changes keep the approved contract.

## Sources

- `blt show B42`
- `.blt/docs/3bb20d/review/round-03/handoff.md`
- `.blt/docs/3bb20d/review/round-02/decision.md`
- `.blt/docs/3bb20d/review/round-03/audit-lead.md` (lead-1 through lead-8)
- `blt-crew status B42` (no other round 03 reports)
