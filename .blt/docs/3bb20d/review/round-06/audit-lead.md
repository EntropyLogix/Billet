# Audit: B42, round 06 (lead)

## Verdict

changes needed

## Code state

Crew reported that the code matches the handoff: `HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff 7409bf2e6d67 untracked 625834dc505e`.
`main` is now `33a8d79`, 8 commits after the worktree's HEAD (see lead-5).

## Findings

### lead-1 (P2) `## Work` tells the last round, not the work

- Where: `crew/bin/crew:1471-1473` (`archive_source "$(archive_handoff)" Summary`, only the last handoff).
- Problem: Contract point 3 asks for "what the work changed". The summary takes the `Summary` of the last handoff. That text tells what the last round fixed.
- Reproduce: Clone Billet `main` at `33a8d79` into `tmp/`. Run the worktree's `crew/bin/crew archive B38`, then `B23` and `B34`. `## Work` says: B38 "Test that both role prompts show the exact new text before the approved update."; B23 "Round 10 implements D1 and D2 of the round-09 decision with tests only; no product code changed ..."; B34 "Fixes D1–D7 of the round-06 decision. ...".
- Expected: `## Work` says what the issue changed in the product, in a few short sentences.

### lead-2 (P2) Decisions and rejected points are long copies of review text

- Where: `archive_summary` and `archive_notes`, `crew/bin/crew:1368-1388,1436-1500`.
- Problem: Contract point 3 asks for the person's decisions with reasons and rejected points worth keeping, short and in simple Basic English. The script copies every `Decided by the person` section and every rejected row as written.
- Reproduce: Same clone. B38 `## Decisions` has 9 lines; 8 only say that no contract or scope point went to the person. B34 has 16 decision lines, some longer than 900 characters, and all 16 rejected rows, with mutant names such as "M19, M20, M21, M22". The B34 summary is 11,557 bytes. The text is the old text of the rounds, not Basic English.
- Expected: Only choices of the person with their reasons, and only rejected points that are useful later. Short, in simple Basic English. No routine review lines.

### lead-3 (P2) `## Commits` is empty for most real issues

- Where: `archive_commits` and `archive_commit_range`, `crew/bin/crew:1390-1434`.
- Problem: Contract point 3 asks for the commits of the work. In real Billet history the section is empty for B23, B34, B35 and B38, with no word why. B35 has a `Change:` proof (`823c58e7…`) and its closing summary says "Merged to main in 728f73a". After the rebase the normalized diff of `728f73a` is `8e2e289b…`, so the proof does not match and nothing is listed. B38 (work `b7e6f8d`) has no `Change:` line. Only B36 and B39 got a commit.
- Reproduce: Same clone; archive B23, B34, B35, B38, B36, B39 and read `## Commits`. For B35: `git diff-tree -p -U0 --no-renames --binary --full-index 728f73a^ 728f73a -- . ':(glob,exclude)**/.blt/**' | sed -e 's/^@@ .*/@@/' -e '/^index /d' | git hash-object --stdin` prints `8e2e289b…`.
- Expected: The summary names the commits of the work. When they cannot be found, it says so and still names something useful, for example the commit that closed the issue.

### lead-4 (P3) Empty rejected sections leave stray lines

- Where: `crew/bin/crew:1484-1485`.
- Problem: The filter drops `| None |` rows only.
- Reproduce: Same clone. B38 `## Rejected points` keeps a line `None.`. B35 keeps a table header with no rows.
- Expected: An empty section shows no stray `None.` line and no empty table.

### lead-5 (P2) The worktree holds old copies of other issues' work and cannot be rebased

- Where: `/config/workspace/Billet-b42`, HEAD `0c71dbe`; `main` `33a8d79`.
- Problem: AGENTS.md: a branch is made from the current `main`, integrated with `git rebase main`, and a commit holds only the current task. The worktree's uncommitted changes include work of other issues that is now on `main` (`5e62594` contract audit, `2ae09ae` memory). `crew/roles/contract-audit.md`, `crew/templates/contract-audit.md`, `crew/roles/architect.md`, `crew/roles/designer.md`, `crew/roles/lead.md`, `src/mcp.rs` and `src/instructions.rs` are byte-identical to `main`. `src/commands.rs` and `crew/roles/dev.md` are byte-identical to `2ae09ae`; `main` changed both later (`b7e6f8d`). `README.md` and `SPEC.md` hold older text of the memory work. The closer's step 1 would commit all of it as B42, and step 2 stops on conflicts.
- Reproduce: Clone the repository into `tmp/`, check out `0c71dbe`, copy the worktree files over it (without `.git`, `target`, `tmp`), commit, then `git rebase origin/main`. Conflicts: `README.md`, `SPEC.md`, `crew/README.md`, `crew/SKILL.md`, `crew/bin/crew`, `crew/roles/dev.md`, `tests/cli.rs`, and several `.blt` files.
- Expected: The worktree is based on the current `main`, `git diff` outside `.blt` holds only B42 changes, and the gates pass there. B38 had the same case (its lead-5); the person then chose a new branch from current `main` and dropped the old uncommitted changes.

### lead-6 (P3) No test for the summary in role `Read:` lists

- Where: `collect`, `crew/bin/crew:402`.
- Problem: Mutant M18 (`false && add_document` for `summary.md`) survives all archive tests. Only the `status` `Read:` line is tested.
- Reproduce: Apply M18 in a copy and run `cargo test --locked --test cli archive`: 25 passed.
- Expected: A test checks that a role's `Read:` list names `summary.md` of an archived issue, or the line is removed if no role needs it.

## Verified claims

- Gates in the worktree: `cargo fmt --all -- --check` pass, `sh -n crew/bin/crew` pass, `cargo clippy --locked --all-targets -- -D warnings` pass, `cargo test --locked` 11 library and 141 CLI tests pass.
- Round 05 D1: `crew_archive_refuses_reopened_issue_before_swap` (`tests/cli.rs:11458-11492`) checks exit 2, no `archived`, same HEAD and index, `old.md` kept, issue open. Mutant M01 (no closed check in `archive_apply`) is killed by it.
- Round 05 D2: `crew_archive_rejects_unstaged_hook_changes_to_archive_files` (`11495-11536`) covers a draft file, a rewritten summary and a symlink. M06 (`archive_candidate_documents_match` always true) is killed by it.
- Round 05 D3: `crew_archive_summary_lists_the_proven_integrated_range` (`11539-11615`) checks the three work commits, both rebase cases. M07 (only the tip) and M14 (no range) are killed. In real history it lists commits only for B36 and B39 (lead-3).
- Round 05 D4: `crew_archive_keeps_unlabelled_note` (`11618-11669`). M08 (drop unlabelled notes) and M19 (keep routine `dev` notes) are killed.
- Round 05 D5: `crew_archive_summary_keeps_choices_and_results_without_round_steps` (`11672-11752`) passes and M09 (first handoff) is killed. The B34 summary fell from 48,486 bytes (round 05) to 11,557 bytes, but real summaries still fail point 3 (lead-1, lead-2).
- Point 2: M02 (no closed check in `archive_one`), M03 (never archived), M04b (no dirty check and no match check), M05 (no upstream check) are killed. M04 (only the porcelain check removed) survives; it is equivalent, because `archive_documents_match` refuses the same cases (M04b proves it).
- Point 1 `--release`: M16 (`blt list --release` without `--status closed`) survives; equivalent. A probe shows `blt update --release` refuses an open issue and `blt reopen` clears the release.
- Points 4 and 5: M13 (`git add -A -f -- .`) is killed by 4 tests; M15 (other commit message) is killed. In the clone, the six archive commits changed only `.blt/docs/KEY/`; the message `Archive issue documents` follows AGENTS.md.
- Point 6: M12 (no `Archived: yes`) is killed. In the clone, `blt check` says `registry is clean` and `status B34` shows `Archived: yes` and the summary under `Read:`.
- Point 7: M17 (no restore) is killed by 4 tests.
- Point 3 links: M10 (no rejected points), M11 (no design decisions), M20 (`git show HEAD:` instead of the full commit) are killed.
- Point 8: `crew/bin/crew flow` prints row 6 with both archive forms; `crew/README.md:24` and `crew/SKILL.md:3-4,30` name the archive.

## Not verified

- Whether `## Work` and `## Decisions` can be good enough from a script at all. lead-1 to lead-3 come from rules that pick text; only a writer who reads the documents can make a short Basic English record. Confirm by the person's choice of the archivist's form.
