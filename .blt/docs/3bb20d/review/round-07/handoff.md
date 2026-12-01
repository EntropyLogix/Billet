# Handoff: B42, round 07

## Summary

The B42 work is now alone on `b42-add-archivist`, made from the current
`main` (33a8d79) in `../Billet-b42`. The archivist is now an agent role in
two steps: `blt-crew archive ID...` / `--release NAME` checks and prints the
role; the agent writes each `summary.md`; `blt-crew archive --finish ID...`
checks again, checks each summary, removes the other documents and makes
one commit. The rules that built summaries are removed.

## Changes

- D1: Saved the old worktree state in `tmp/b42/` of the main checkout
  (`worktree.patch`: full diff of the old worktree outside `.blt`;
  `untracked.tar`: its new files; `blt-copy.tar`: its `.blt` copy;
  `b42-only.patch`: only the B42 change). I made `b42-only.patch` as the
  diff between the old worktree and `0c71dbe` + `5e62594` + `2ae09ae`
  (the contract audit and memory work, now on `main`), then took out the
  old memory text that this diff still held (README.md, SPEC.md, one
  test row). Then `git reset --hard main` on `b42-add-archivist` (the
  person allowed dropping the old copies) and `git apply --3way` of
  `b42-only.patch`. I resolved the 4 conflicts with the supervisor work of
  `main` by keeping both sides (usage, SKILL.md hint and exception,
  README loop row, the usage test).
- D2, start step (`role_archive`, `archive_one`, `archive_role` in
  `crew/bin/crew`): the point 2 checks run as before, before any output.
  Then crew prints `Role:  archivist`, `Issues:`, `Root:`,
  `Full documents commit:` (HEAD), `Read:` (each `blt show ID`, each
  documents directory, the template), `Write:` (each
  `.blt/docs/KEY/summary.md`), `Finish: blt-crew archive --finish ID...`,
  the instructions of the new `crew/roles/archivist.md`, and for each
  issue a `--- full documents of ID ---` block with the
  `Full documents commit:` line and one `git show 'COMMIT:PATH'` line for
  each old file (or `No old documents.`). The agent copies this block into
  `## Full documents`, so it does not have to quote paths. The start
  changes no file. A missing template is refused at start.
- D2, instructions (`crew/roles/archivist.md`, Basic English): read the
  issue, its notes, its documents, AGENTS.md and `git log`; write each
  summary from the template, first heading `# Archive: ID`, headings
  kept and none added; `## Work` what the product got, not the last round;
  `## Decisions` only the person's choices with reasons; `## Rejected
  points` only useful ones or `None.`; `## Commits` the commits found, or
  one line that says none were found and names the closing commit;
  `## Full documents` the printed block. Change no other file, then run
  the `Finish:` command; fix a summary when it refuses because of one,
  else stop and tell the person.
- D2, finish step (`archive_one`, `archive_check_documents`,
  `archive_status`, `archive_documents_match`, `archive_summary_problem`,
  `archive_shown`, `archive_apply`): the point 2 checks run again with
  `summary.md` the only allowed change in each directory (git status
  excludes only that path; the file count and bytes check skip only that
  file). Each summary must exist, be a regular file (not a link), hold the
  rendered template headings in order, and have, for each file of the
  directory in HEAD, a `git show COMMIT:PATH` line (bare or in single
  quotes, COMMIT hex) whose object has the same blob as HEAD. An issue
  counts as already archived only when its directory holds only
  `summary.md` and matches HEAD with no changes. `archive_apply` copies
  each summary, checks the copy again, moves the old directory aside,
  checks it still matches HEAD and the summary did not change, puts in the
  directory with only the summary, and commits with the same safe steps
  as before (private index, hook checks, restore on failure, same
  message). A refusal says the issues left and `Next:` names the exact
  command to run again (`archive --finish ID...` for the finish step).
- D2, removed: `archive_summary`, `archive_source`, `archive_notes`,
  `archive_commits`, `archive_commit_range`, `archive_handoff`,
  `archive_section`, the `accepted_on_main` arguments and `PROOF_BASE`/
  `PROOF_TIP` they needed, `BODY`/`CLOSING` in `load`, and their 7 tests.
  `crew/bin/crew` now has no diff to `main` in `accepted_on_main` and
  `load`.
- D2, docs: usage lines for `archive`; `archive --finish ID...` is in the
  internal forms (for the archivist, not for people). `crew/README.md`:
  loop row 6 (so `blt-crew flow`) shows both steps; Layout names
  `archivist.md` and `summary.md`; a Role details paragraph describes the
  two steps. `crew/SKILL.md`: `archive` in the roles list, hint and
  description; the exceptions paragraph says the archivist runs the
  `Finish:` command.
- D3: kept the `collect` line and tested it: a reopened archived issue
  lists `summary.md (archive summary)` under the developer's `Read:`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 base | `git merge-base HEAD main` = `git rev-parse main` = `33a8d7949462c67ce9a4754c5c8fcfe005dae3f9` (run in `../Billet-b42`) |
| D1 only B42 files | `git diff main --stat` lists only `crew/README.md`, `crew/SKILL.md`, `crew/bin/crew`, `tests/cli.rs`; new files `crew/roles/archivist.md`, `crew/templates/summary.md` |
| D1 identical files | `git diff --quiet main -- crew/roles/contract-audit.md crew/templates/contract-audit.md crew/roles/architect.md crew/roles/designer.md crew/roles/lead.md src/mcp.rs src/instructions.rs README.md SPEC.md crew/roles/dev.md src/commands.rs` exit 0 |
| D1 patch saved | `tmp/b42/worktree.patch`, `tmp/b42/untracked.tar`, `tmp/b42/blt-copy.tar`, `tmp/b42/b42-only.patch` in `/config/workspace/Billet` |
| D2 start prints role, changes nothing | `crew_archives_closed_issue_documents` tests/cli.rs:11885 (HEAD, index, status same), 11888 (`Role:  archivist`), 11904-11914 (Write paths, Read lines), 11921 (`Finish:` ends with `archive --finish IDs`) |
| D2 finish success | same test: 11954 (each `git show` line gives the old bytes), 12001 (commit holds only `A` summaries and `D` old files in the two directories), 11974 (`Archived: yes`), 12018 (`blt check`), staged outside file kept; `crew_archives_closed_issue_without_documents` tests/cli.rs:12035 |
| D2 start refusals and `--release` | unchanged tests: `crew_archive_refuses_open_and_dirty_documents` :12184, `..._documents_missing_from_upstream` :12212, ignored, deleted, assume-unchanged, linked outputs, newline ID, `crew_archive_reports_release_lookup_failure` :12461; `--release R1` in :11847 |
| D2 finish refusals, nothing changed | `crew_archive_finish_refuses_bad_summaries` tests/cli.rs:12066; cases missing, link, heading, order, git show, old commit (bytes of an older commit), extra file, old changed, reopened; asserts at :12153 (HEAD, index, status) and :12154 (document names and bytes) |
| D2 hooks, retry, races | `crew_archive_rejects_commit_with_outside_hook_changes` :12377, `crew_archive_rejects_unstaged_hook_changes_to_archive_files` :12805, `crew_archive_retries_two_issues_after_commit_failure` :12612, `crew_archive_refuses_edit_after_preflight` :12331, `crew_archive_refuses_reopened_issue_before_swap` :12765, all on `--finish` |
| D2 git show in nested registry | `crew_archive_links_to_full_documents_from_nested_registry` :12717 (space, quote, nested file, old top `summary.md`) |
| D2 aliases, template | `crew_archive_processes_aliases_once` :12676; `crew_archive_refuses_missing_summary_template` :12486 |
| D2 mutants | Each mutant applied to `crew/bin/crew`, then `cargo test -q --test cli archive`: no heading check KILLED (bad_summaries); no `git show` check KILLED (bad_summaries); extra new file allowed (status and count checks off in finish) KILLED (bad_summaries, edit_after_preflight); no closed check in `--finish` (both checks) KILLED (bad_summaries, reopened_before_swap); closed check removed only in `archive_apply` KILLED (reopened_before_swap) |
| D2 docs | `crew_shows_people_only_the_usage_forms` tests/cli.rs:11604 (internal form at :11624, hint equals usage); `crew_review_loop` flow row at tests/cli.rs:7381 |
| D3 | `crew_dev_reads_summary_of_reopened_archived_issue` tests/cli.rs:12162, assert :12176; mutant `false && add_document` in `collect` (crew/bin/crew:439) KILLED |

## Checks run

- `cargo fmt --all -- --check`: ok
- `cargo clippy --locked --all-targets -- -D warnings`: ok
- `cargo test --locked --lib --test cli`: 11 + 143 passed
- `cargo +1.89 test --locked`: 11 + 0 + 143 + 0 passed

## Disputed

None. Two mutants survive and are equivalent: removing only the git
status check in finish (the file count check refuses the same extra
file), and removing only the closed check of `archive_one` in finish
(`archive_apply` refuses the same reopened issue with the same message
before any change).

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b42
Branch: b42-add-archivist
Fingerprint: HEAD 33a8d7949462c67ce9a4754c5c8fcfe005dae3f9 diff 14ace37a329a untracked 0a1044110251
