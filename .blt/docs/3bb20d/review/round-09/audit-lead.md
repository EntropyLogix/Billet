# Audit: B42, round 09 (lead)

## Verdict

accepted

## Code state

Crew reports that the code matches the handoff: `HEAD 33a8d7949462c67ce9a4754c5c8fcfe005dae3f9 diff 453c1b96b8c4 untracked 464fdac47eba` in `/config/workspace/Billet-b42` (branch `b42-add-archivist`). It was checked again after the mutant runs: the same fingerprint.

## Findings

None.

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --all -- --check` OK; `cargo clippy --locked --all-targets -- -D warnings` OK; `cargo test --locked`: 11 unit tests and 152 cli tests passed, 0 failed.
- Previous decision (round 08), D1–D3: all done.
  - D1: `tests/cli.rs:13165` `crew_archive_refuses_staged_only_document_changes`. Line 13180 asserts `git status` shows `MM`; line 13182 asserts the staged blob; line 13196 runs both refusals (`archive ID` with "documents of ID have changes that are not in a commit", `archive --finish ID` with "… other than summary.md", exit 2 by `crew_refused`); lines 13197-13203 assert the snapshot, the files and the staged blob do not change. Mutant 4 below kills it.
  - D2: `tests/cli.rs:13279` `crew_archive_warns_only_above_3072_bytes`. Line 13296 asserts the sizes 3072 and 3073; lines 13311-13317 assert exactly one warning, for the 3073-byte summary; both issues are archived with exit 0. Mutant 7 below kills it.
  - D3: `crew/roles/archivist.md` last paragraph: "Give the person each `blt-crew: warning:` line that the `Finish:` command printed, as it is, with its summary path, so that a person looks at that summary." `tests/cli.rs:11936` checks this text in the role output. Mutant 16 below kills it.
- No product code changed in this round: the handoff says so, and the changed code is the same as in round 08 apart from tests and the role line (`git status` in the worktree shows only the files of B42).
- Mutants per contract point (copy of the worktree in `tmp/`, one change at a time, `cargo test --locked --test cli crew`; baseline in the copy: 83 passed, 0 failed). Every mutant was killed:
  - 1 (`--release` ignored: `blt list --status closed --json`): killed by `crew_archive_reports_release_lookup_failure`, `crew_archives_closed_issue_documents`.
  - 2 (open issue accepted: `if [ "$STATUS" != closed ]` → `if false`): killed by `crew_archive_refuses_open_and_dirty_documents`.
  - 3 (archived issue never skipped): killed by `crew_archive_refusal_names_issues_left`, `crew_archives_closed_issue_documents`.
  - 4 (staged-only check `[ -z "$dirty" ] || archive_refuse "$changed"` → `true`): killed by `crew_archive_refuses_staged_only_document_changes`.
  - 5 (upstream check → `true ||`): killed by `crew_archive_refuses_documents_missing_from_upstream`, `crew_archive_finish_refuses_documents_missing_from_upstream`.
  - 6 (`archive_documents_match` check → `true`): killed by `crew_archive_refuses_assume_unchanged_edit`.
  - 7 (`-le 3072` → `-lt 3072`): killed by `crew_archive_warns_only_above_3072_bytes`.
  - 8 (`-le 3072` → `-le 999999`, no warning): killed by `crew_archive_warns_about_large_summary`, `crew_archive_warns_only_above_3072_bytes`.
  - 9 (no `git show` check of the summary → `true || {`): killed by `crew_archive_refuses_unescaped_quote_in_git_show`, `crew_archive_finish_refuses_bad_summaries`.
  - 10 (commit adds the whole tree: `add -A -f -- .`): killed by `crew_archive_rejects_commit_with_outside_hook_changes`, `crew_archives_closed_issue_without_documents`, `crew_archive_retries_two_issues_after_commit_failure`, `crew_archives_closed_issue_documents`.
  - 12 (commit message `archive`, with the message check changed too): killed by `crew_archives_closed_issue_documents`.
  - 13 (no `Archived: yes` line in `status`): killed by `crew_archives_closed_issue_documents`.
  - 14 (summary not listed under `Read:`): killed by `crew_dev_reads_summary_of_reopened_archived_issue`.
  - 15 (no issues-left line on refusal): killed by 7 tests, among them `crew_archive_refusal_names_issues_left`.
  - 16 (role text without the warning sentence): killed by `crew_archives_closed_issue_documents`.
  - The script and the role file were compared with the saved copies after all runs (`cmp`: same). The copy was deleted.
- Contract point 6, `blt check`: `tests/cli.rs:12032` runs `ok(&c.root, &["check"])` after an archive; the full suite passes.
- Contract point 8, documents: `crew/bin/crew flow` has the archive step as step 6, "optional, after a release" (line 12 of its output). `git diff crew/SKILL.md crew/README.md` names both forms (`archive ID...`, `archive --release NAME`), the archivist role, the archive paragraph, and `Archived: yes` with the summary under `Read:`.
- Contract point 1, "never pushes": `grep -n push crew/bin/crew` finds no push command in the archive code.

## Not verified

None.
