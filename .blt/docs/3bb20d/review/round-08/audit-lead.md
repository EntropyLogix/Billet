# Audit: B42, round 08 (lead)

## Verdict

changes needed

## Code state

Crew reports that the code matches the handoff: `HEAD 33a8d7949462c67ce9a4754c5c8fcfe005dae3f9 diff 9a040ae2ab0f untracked 0b668cc550e8` in `/config/workspace/Billet-b42` (branch `b42-add-archivist`).

## Findings

### lead-1 (P2) No test protects the refusal of staged-only document changes

- Where: `crew/bin/crew` `archive_check_documents` (`[ -z "$dirty" ] || archive_refuse "$changed"`); `tests/cli.rs` archive tests.
- Problem: Contract point 2 says crew refuses when the documents have changes not in a commit. A change that is only in the index (staged, while the file on disk equals HEAD) is caught only by the `git status` check, because `archive_documents_match` compares the disk with HEAD. No test has such a change, so the mutant that drops this check survives the whole crew suite. With that mutant, the archive goes on and the staged content is lost (it becomes a dangling blob).
- Reproduce: In a copy, replace `[ -z "$dirty" ] || archive_refuse "$changed"` with `true` and run `cargo test --locked --test cli crew`: all pass. Then in a registry with a committed `old.md` for a closed issue: `echo staged-only > old.md; git add old.md; echo old > old.md` (status `MM`). The real code refuses with "documents of B1 have changes that are not in a commit" (checked). The mutant starts, finishes (`B1: archived`), and `git fsck --lost-found` shows the staged blob as dangling (checked).
- Expected: A test with a staged-only document change, on start and on `--finish`, that is refused with no file, index entry, or commit changed. The mutant above must fail.

### lead-2 (P3) The large-summary boundary is not tested

- Where: `crew/bin/crew` `role_archive` (`[ "$archive_size" -le 3072 ]`); `tests/cli.rs:13189` `crew_archive_warns_about_large_summary`.
- Problem: The contract says "larger than 3072 bytes". The test uses a summary of more than 3300 bytes and a small one. The mutant `-le 3072` → `-lt 3072` (warn at exactly 3072 bytes) survives.
- Reproduce: In a copy, make that change and run `cargo test --locked --test cli crew`: all pass.
- Expected: A test where a summary of exactly 3072 bytes gives no warning and one of 3073 bytes gives one. The mutant must fail.

### lead-3 (P3) The archivist is not told to pass the size warning to the person

- Where: `crew/roles/archivist.md` (last line: "tell the person the issues that are archived, the archive commit, and the issues that are not done").
- Problem: The warning exists "so that a person looks at it" (contract point 3), but it goes to the stderr of the `Finish:` command, which the archivist agent runs. The role says only that crew warns; it does not tell the agent to give the warning to the person. The person may never see it.
- Reproduce: `grep -n warn crew/roles/archivist.md` gives only step 2 ("crew warns when `summary.md` is larger than 3072 bytes").
- Expected: The role's last step also tells the person each warning that `Finish:` printed, with the summary path.

## Verified claims

- Gates (run in the worktree): `cargo fmt --all -- --check` OK; `cargo clippy --locked --all-targets -- -D warnings` OK; `cargo test --locked` 11 + 150 passed, 0 failed.
- Previous decision, D1–D9: all done.
  - D1: probe with documents `a b's [x]*.md`, `ü.md`, `back\slash.md` and a nested `review/round-01/handoff.md`: start prints correct `git show` lines, finish archives, and each line run in `sh` gives the bytes. `archive_is_archived` now uses `-mindepth 1 -maxdepth 1 ! -name summary.md`. Mutant "do not take the summary off the count" killed by many archive tests; mutant `! -path "$ROOT/$1/summary.md"` in place of `! -name summary.md` killed by `crew_archive_finishes_registry_below_git_quoted_directory`.
  - D2: mutant without the `'\''` check killed by `crew_archive_refuses_unescaped_quote_in_git_show`.
  - D3: probe from another directory with `BLT_DIR`: `Finish: BLT_DIR=<registry>/.blt blt-crew archive --finish B1`. Mutant without the prefix killed by `crew_archive_prints_commands_with_blt_dir`.
  - D4: probe `archive B9` (unknown) prints "cannot read issue B9", "No issues were archived in this run; issues left: B9", and the retry `Next:`. Mutants without `archive_left` and without the command in `Next:` both killed.
  - D5: mutant M2e (no `archive_clean` on start) killed by `crew_archive_start_refuses_unsaved_summary_only_documents`; upstream mutant killed by `crew_archive_finish_refuses_documents_missing_from_upstream` and `crew_archive_refuses_documents_missing_from_upstream`.
  - D6: mutants "no `FNR == 1` rule" and "headings as subsequence" killed by `crew_archive_finish_refuses_bad_summaries`.
  - D7: probe with a 3775-byte summary: exit 0, one line on stderr `blt-crew: warning: .blt/docs/6aba39/summary.md has 3775 bytes, more than 3072; a person looks at it`. Mutant threshold 30720 killed. Boundary: lead-2.
  - D8, D9: read in `git diff crew/SKILL.md crew/README.md`; both forms named, archive paragraph after the closer section.
- Mutants per contract point (copy in a temporary directory, `cargo test --locked --test cli crew`):
  - 1 (`--release` ignores the release): killed.
  - 2 (open issue accepted in `archive_one`): killed; (already archived never skipped): killed; (upstream ignored): killed; (disk match skipped): killed; (`git status` check dropped): survived, lead-1.
  - 3 (no `git show` check): killed; (warning threshold): killed; (boundary `-lt`): survived, lead-2.
  - 4 (`git add -A` of the whole tree): killed; (archived with other files present): killed.
  - 5 (other commit message): killed.
  - 6 (no `Archived: yes` block): killed; (summary not in `Read:` of roles): killed. `blt check` after archive: `registry is clean` (probe).
  - 7 (no issues-left line): killed; (no retry command): killed.
- Equivalent mutants, not findings: the index-flag check (`!/^H /` never true) survives because `archive_documents_match` hashes the disk files against HEAD and so refuses every hidden edit or removal; `m == n` → `m >= n` in the heading check is equivalent because `++m > n` already sets `bad`. Warning on stdout instead of stderr survives, but the contract does not name the stream.
- Probe, release flow: `archive --release R1` takes only B1 and B2 (B3 is in R2); finish makes one commit `Archive issue documents` with only the two summaries and the removals; a staged `staged.txt` outside stays staged and out of the commit; a second run says both are already archived and "No documents needed archiving."; nothing pushed (no push in the code).

## Not verified

None.
