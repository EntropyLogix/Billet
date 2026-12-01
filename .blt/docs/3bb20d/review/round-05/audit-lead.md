# Audit: B42, round 05 (lead)

## Verdict

changes needed

## Code state

Crew reported that the code matches the handoff: `HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff 90b0924aac0c untracked 625834dc505e`.

## Findings

### lead-1 (P1) Archive can remove documents from a reopened issue

- Where: `crew/bin/crew:1484-1486,1573-1578`.
- Problem: The first read checks that the issue is closed. The second read takes its new state but does not check it. Archive can remove the documents of an open issue.
- Reproduce: In a saved test repo, start `archive B1` on a closed issue. A `blt` wrapper runs `blt reopen B1 --reason "More work"` before the second `blt show`. Archive exits 0, says `B1: archived`, advances HEAD, and removes `old.md`. `blt show B1 --json` says `open`.
- Expected: Stop with no archive commit, keep the documents, and leave the issue open.

### lead-2 (P1) Archive can report success with the wrong files

- Where: `crew/bin/crew:1543-1553,1606-1614`.
- Problem: The private commit check covers the Git tree but not the files on disk after the hooks. A hook can change the summary or add a file without staging it.
- Reproduce: On a closed test issue with saved docs, install a `pre-commit` hook that writes `draft.md` beside `summary.md` and exits 0. `archive B1` reports success. The commit has only `summary.md`, the directory has two files, `status B1` does not say `Archived: yes`, and an archive retry refuses. In a separate run a hook rewrote `summary.md`: archive also exited 0, with different summary bytes on disk and in HEAD.
- Expected: Success leaves only the same summary on disk and in the commit. If the hook breaks this rule, stop and keep the old docs and HEAD.

### lead-3 (P2) Archive lists only the last commit of proven work

- Where: `crew/bin/crew:1393-1404`; `accepted_on_main` at `crew/bin/crew:1005-1026`.
- Problem: The saved change can prove a range of commits. Archive prints only the tip of that range.
- Reproduce: In a linked worktree, make two work commits and leave a third file uncommitted. Record the handoff and run crew close to save the `Change:` proof. Commit the third file, rebase, merge, close and commit the registry. Make one later unrelated commit. `archive B1` lists only `Add third part` under `## Commits`; the two other work commits are in main but missing from the summary.
- Expected: List all three proven work commits and no base, registry or unrelated commit.

### lead-4 (P2) A note without an author label can lose a person's choice

- Where: `crew/bin/crew:1354-1369`; `src/commands.rs:2966-2979`.
- Problem: The archive keeps notes by `person` or notes with a word from a fixed list. `blt note` does not require `--by`, and a person's note can state a choice and reason without those words.
- Reproduce: Run `blt note B1 "Use a single command so old scripts still work."` without `--by`, then close, commit and archive the issue. The note is in the issue but absent from `## Decisions`. The round's test gives the same note `--by person`.
- Expected: Keep the choice and its reason, with or without that label. Still omit routine agent notes.

### lead-5 (P2) Archive copies whole sections instead of making a short summary

- Where: `crew/bin/crew:1334-1351,1417-1450`.
- Problem: Archive copies raw sections from every round, including old change requests and test steps. It does not reduce them to the work, choices, reasons and useful rejected points.
- Reproduce: In a disposable clone of Billet main at `3e0a77f`, run the reviewed `crew/bin/crew archive B34`. It replaces 21 files with a 48,486-byte, 665-line `summary.md`. It copies round change requests as headings and their steps as text. The full files are already linked under `## Full documents`.
- Expected: Keep a short record of the result, choices and reasons. Keep full round text in Git and use the links to read it.

## Verified claims

- `sh -n crew/bin/crew`, `cargo fmt --all -- --check`,
  `git diff --check -- crew/bin/crew tests/cli.rs`, and
  `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked --lib --test cli` and `cargo +1.89 test --locked`
  each passed 11 library and 136 CLI tests. The second also passed the
  doc-test step (no tests). The test temp root was under `tmp/`; it kept
  Git and Billet from finding the real registry.
- I read the assertions for the round 04 decision. D1 keeps a late edit
  or removal before the swap (10931-10954); D2 rejects a staged hook
  change outside the docs and keeps the real index (10975-10998), and
  a failed hook can be retried for two issues (11255-11298). D3 rejects
  a newline in one ID and takes aliases once (11015-11036, 11309-11315).
  D4 tells a failed lookup from an empty release and refuses a missing
  template (11045-11060, 11089-11100). D5 finds one integrated work
  commit and keeps the clean fingerprint case (11145-11152,
  10836-10865). D6 keeps the labeled notes and other decision sources
  and takes the repeated rejection once (11393-11408). D7 checks the
  exact subject (10619-10622). All these assertions are in `tests/cli.rs`.
  Findings 1-4 cover cases beyond those tests.
- A local bare upstream kept its old branch tip while archive added a
  local commit. `crew_archives_closed_issue_documents` also checks the
  one-commit rule, selected paths, outside stage state, `Read:`, and
  `blt check` (`tests/cli.rs:10580-10654`).
- Each mutant below failed the listed test in a disposable source copy.
  I ran 18 mutants; none survived.

| Point | Mutant | Test that failed |
| --- | --- | --- |
| 1 | Drop the release filter | `crew_archives_closed_issue_documents` |
| 2 | Let open issues through | `crew_archive_refuses_open_and_dirty_documents` |
| 2 | Do not skip an archived issue | `crew_archives_closed_issue_documents` |
| 2 | Do not check upstream | `crew_archive_refuses_documents_missing_from_upstream` |
| 3 | Use `HEAD` in the links instead of the saved hash | `crew_archive_links_to_full_documents_from_nested_registry` |
| 4 | Stage `outside.txt` along with the docs | `crew_archives_closed_issue_documents` |
| 5, D7 | Use `archive issue documents.` as the subject | `crew_archives_closed_issue_documents` |
| 6 | Print `Archived: no` | `crew_archives_closed_issue_documents` |
| 7 | Do not restore the old docs on failure | `crew_archive_retries_two_issues_after_commit_failure` |
| 8 | Drop the archive row from the loop | `crew_review_loop` |
| D1 | Skip the byte check after the move | `crew_archive_refuses_edit_after_preflight` |
| D2 | Do not check the tree made with hooks | `crew_archive_rejects_commit_with_outside_hook_changes` |
| D3 | Split a multiline ID | `crew_archive_rejects_newline_in_explicit_id` |
| D3 | Take an alias twice | `crew_archive_processes_aliases_once` |
| D4 | Treat a failed release lookup as empty | `crew_archive_reports_release_lookup_failure` |
| D4 | Continue after a template error | `crew_archive_refuses_missing_summary_template` |
| D5 | Do not print the commit found by the saved proof | `crew_archive_summary_includes_integrated_work_commit` |
| D6 | Drop the rule for notes labeled `person` | `crew_archive_preserves_decisions_and_reasons` |

## Not verified

None.
