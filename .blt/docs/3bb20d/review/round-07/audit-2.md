# Audit: B42, round 07 (2)

## Verdict

changes needed

## Code state

Worktree: `/config/workspace/Billet-b42` (branch `b42-add-archivist`)
Code: matches the handoff (`HEAD 33a8d7949462c67ce9a4754c5c8fcfe005dae3f9 diff 14ace37a329a untracked 0a1044110251`)

## Findings

### 2-1 (P1) `archive --finish` refuses clean documents in non-ASCII directories when `summary.md` is tracked

- Where: `crew/bin/crew:1369-1372` (`archive_documents_match`)
- Problem: `git ls-tree -r --name-only` runs without `-z` or `-c core.quotePath=false`. Under Git's default `core.quotePath=true`, paths with non-ASCII UTF-8 characters (or double quotes / backslashes) are C-quoted in double quotes with octal escapes (for example `"r\303\251pertoire/.blt/docs/<key>/summary.md"`). When `archive_skip=yes` and `summary.md` already exists in `HEAD` (as when re-archiving a reopened issue or replacing an old `summary.md`), `awk -v skip="$archive_prefix$path/summary.md" '$0 != skip'` fails to filter out the C-quoted `summary.md` line from `saved` (and `awk -v` also interprets backslashes in `skip`). `saved` then has one more line than `disk`, and `--finish` falsely refuses.
- Reproduce: In a git repo with a registry in `répertoire/`, close `B1`, commit `.blt/docs/<key>/old.md` and `.blt/docs/<key>/summary.md`, run `crew archive B1` in `répertoire/` (exits `0`), write a valid new `summary.md` with the printed `git show` lines, and run `crew archive --finish B1`. It exits `2` with `blt-crew: documents of B1 have changes other than summary.md`.
- Expected: `archive_documents_match` compares unquoted paths so `archive --finish` accepts a valid `summary.md` change in non-ASCII and backslash directory names when `summary.md` is tracked in `HEAD`.

### 2-2 (P2) `archive_shown` accepts `git show` lines with unescaped single quotes that fail in `sh`

- Where: `crew/bin/crew:1415-1420` (`archive_shown`)
- Problem: In `archive_shown`, `case $object in \'*\')` matches any argument that starts and ends with `'`, then strips only the outer quotes and turns `'\''` into `'`, leaving any raw unescaped `'` inside the string intact. `git rev-parse --verify "$commit:$file"` resolves the blob, so `archive --finish` accepts a syntactically broken `git show` line, removes the old documents, and commits a `summary.md` whose command fails when run in a POSIX shell.
- Reproduce: Commit `.blt/docs/<key>/notes with space's.md` for closed `B1`, write `summary.md` with `git show '<HEAD>:.blt/docs/<key>/notes with space's.md'` (unescaped inner `'`), and run `crew archive --finish B1`. It exits `0` (`B1: archived`) and deletes `notes with space's.md`, while `sh -c "git show '<HEAD>:.blt/docs/<key>/notes with space's.md'"` exits `2` with `Syntax error: Unterminated quoted string`.
- Expected: `archive --finish` rejects any single-quoted `git show` line containing unescaped single quotes, so every accepted `git show` line runs cleanly in `sh` and returns the saved bytes (contract point 3, `round-06/decision.md` D2).

### 2-3 (P2) `Finish:` and `Next:` lines omit `BLT_DIR` when `BLT_DIR` names the registry

- Where: `crew/bin/crew:1655` (`archive_role`), `crew/bin/crew:1689-1693` (`role_archive`), `crew/README.md:208-212`
- Problem: When `BLT_DIR` is set (for example `BLT_DIR=/path/to/other/.blt blt-crew archive B1` from another checkout), `Read:` prints `cd ROOT && BLT_DIR=REGISTRY blt show B1`, but `Finish:` prints bare `blt-crew archive --finish B1` without `BLT_DIR`, and `archive_again` in `Next:` also omits `BLT_DIR`. When the archivist runs the exact `Finish:` command as `crew/roles/archivist.md:32` instructs, crew either fails (`no .blt registry found`) or acts on the wrong `.blt` registry in the current directory.
- Reproduce: From a repo `p4` where `B1` is already archived, run `BLT_DIR=/path/to/p1/.blt crew archive B1` (prints `Root: /path/to/p1`, `Read: cd /path/to/p1 && BLT_DIR=/path/to/p1/.blt blt show B1`, `Finish: blt-crew archive --finish B1`), write `summary.md` in `p1/.blt/docs/<key>/summary.md`, then run `crew archive --finish B1` in `p4`. It reads `p4/.blt`, prints `B1: already archived` / `No documents needed archiving.`, and leaves `p1`'s `old.md` unarchived.
- Expected: When `BLT_DIR` is set, `Finish:` and `Next:` include the resolved `BLT_DIR` (matching `Read:` and `crew/README.md:208-212`, and `round-06/decision.md` D2.1 for the exact finish command).

### 2-4 (P2) Refusals in `archive_one` do not say that no issues were archived or list the issues left

- Where: `crew/bin/crew:1331-1335` (`archive_refuse`), `crew/bin/crew:1468-1486` (`archive_one`), `crew/bin/crew:1733-1734` (`role_archive`), `crew/README.md:388`, `.blt/docs/3bb20d/review/round-07/handoff.md:63`
- Problem: Only `archive_apply` failure (`crew/bin/crew:1734`) prints `No issues were archived; issues left: ...`. Every refusal inside `archive_one` (non-closed issue, unsafe path, dirty documents, commit missing from upstream, missing or invalid `summary.md`) exits immediately via `archive_refuse` with only that issue's error and `Next:`. This leaves unconfirmed the claim in `round-07/handoff.md:63` ("A refusal says the issues left") and violates contract point 7, `round-06/decision.md` D2.3 ("On any refusal nothing changes and it says which issues are done and how to go on"), and `crew/README.md:388` ("On a refusal nothing changes, and crew names the issues left").
- Reproduce: (1) With closed `B2` and `B3`, write a valid `summary.md` only for `B2` and run `crew archive --finish B2 B3`. It exits `2` with only `blt-crew: the summary of B3 is missing: ...` and `Next: ...`, without saying no issues were archived or listing `B2 B3`. (2) With `B1` archived, `B2` dirty, and `B3` unarchived in release `R1`, run `crew archive --release R1`. Stdout prints `B1: already archived`, stderr prints only `B2`'s dirty error and `Next:`, without saying no issues were archived or listing `B2 B3`.
- Expected: On every refusal (in `archive_one` as well as `archive_apply`), crew states that no issues were archived in this run and names the issues left, matching contract point 7, D2.3, and `crew/README.md:388`.

### 2-5 (P2) Missing tests for dirty `summary.md`-only directory on start and upstream check on `--finish` (mutants M2e, M2f survive)

- Where: `crew/bin/crew:1475` (`archive_one`), `crew/bin/crew:1357-1362` (`archive_check_documents`), `tests/cli.rs`
- Problem: Two non-equivalent contract mutants survive the full archive test suite:
  1. Mutant `M2e` (`crew/bin/crew:1475`): changing `archive_is_archived "$DOCS" && archive_clean "$DOCS"` so `archive_clean` is skipped when `archive_skip=no` survives `cargo test --locked -q --test cli archive` and `crew_dev_reads_summary_of_reopened_archived_issue`. No test checks `blt-crew archive ID` when `.blt/docs/KEY/` holds only an uncommitted or modified `summary.md` (contract point 2; handoff claim at `round-07/handoff.md:56-58`).
  2. Mutant `M2f` (`crew/bin/crew:1357`): inserting `[ "$archive_skip" = yes ] && return 0` before the upstream check in `archive_check_documents` survives `cargo test --locked -q --test cli archive`. No test verifies that `archive --finish` refuses when the document commit is not on the upstream (`round-06/decision.md` D2.3: "`blt-crew archive --finish ID...` runs the point 2 checks again").
- Reproduce: Apply `M2e` or `M2f` to a copy of `crew/bin/crew` and run `cargo test --locked -q --test cli archive` (all 20 tests pass).
- Expected: Add tests covering (1) `blt-crew archive ID` refusing a directory containing only an uncommitted or edited `summary.md`, and (2) `blt-crew archive --finish ID` refusing when the document commit is not on the upstream, killing both `M2e` and `M2f`.

### 2-6 (P3) `archive_summary_problem` accepts extra and leading `#` headings forbidden by `archivist.md`

- Where: `crew/bin/crew:1439-1444` (`archive_summary_problem`), `crew/roles/archivist.md:17-18`
- Problem: `archivist.md:17-18` states: "The first heading is `# Archive: ID`, with the issue ID. Keep the other headings as they are, in this order, and add no headings." The `awk` check in `archive_summary_problem` only checks whether the template headings appear as a subsequence of lines in `summary.md`, ignoring all other `^#` lines.
- Reproduce: Write a `summary.md` for closed `B1` starting with `# Wrong Title` before `# Archive: B1` and ending with `## Extra section` (with a valid `git show` line), then run `crew archive --finish B1`. It exits `0` (`B1: archived`).
- Expected: `archive_summary_problem` rejects summaries whose headings do not match the exact template headings in order (or `archivist.md` and `archive_summary_problem` match one rule).

### 2-7 (P3) `status` on an archived closed issue prints `Next: none` and `status ID ROUND` prints `handoff: missing`

- Where: `crew/bin/crew:1753-1775` (`role_status`)
- Problem: (1) For unarchived closed issues, `status_next` (`crew/bin/crew:209-212`) omits the `Next:` line when `next_step` is `none`, matching `crew/roles/closer-branch.md:35` and `crew/roles/closer-main.md:26` ("`blt-crew status ID` gives no `Next:` line for a closed issue"). For an archived closed issue, `crew/bin/crew:1774` prints `Next: none`. (2) For an archived closed issue that had review rounds, `blt-crew status ID 1` runs `round_detail` at line `1758` before checking `archive_is_archived`, printing `handoff: missing`, `reports: none`, `decision: none`.
- Reproduce: Close `B1` after one `blt review`, check `crew status B1` (no `Next:` line), archive `B1`, then run `crew status B1` (prints `Next: none`) and `crew status B1 1` (prints `handoff: missing`, `reports: none`, `decision: none`).
- Expected: `status ID` on an archived closed issue omits `Next: none` like other closed issues, and `status ID ROUND` reports that the issue is archived (pointing to `summary.md`) rather than missing files.

### 2-8 (P3) `crew/SKILL.md` omits `archive --release` in the archivist exception and `crew/README.md` splits the closer section

- Where: `crew/SKILL.md:35-36`, `crew/README.md:369-392`
- Problem: (1) `crew/SKILL.md:35-36` says "When the person started `blt-crew archive ID...`, you are its archivist: you run the `Finish:` command it prints", omitting `blt-crew archive --release NAME`. (2) In `crew/README.md`, the archivist paragraph (`369-392`) is inserted in the middle of the closer section, between line `365` ("takes only the files of the accepted change (see below)") and line `394` ("When the closer stopped, `blt-crew close ID` again prints..."), splitting the closer text in two.
- Reproduce: Read `crew/SKILL.md:32-36` and `crew/README.md:339-444`.
- Expected: `crew/SKILL.md:35` mentions both `blt-crew archive ID...` and `blt-crew archive --release NAME`, and the archivist paragraph in `crew/README.md` sits after the closer section rather than inside it.

## Verified claims

- **D1 (`round-06/decision.md` D1, `round-07/handoff.md:85-88`):** Ran `git merge-base HEAD main` and `git rev-parse main` in `/config/workspace/Billet-b42`: both equal `33a8d7949462c67ce9a4754c5c8fcfe005dae3f9`. Ran `git diff main --stat` and `git status --short`: only `crew/README.md`, `crew/SKILL.md`, `crew/bin/crew`, `tests/cli.rs` changed, plus untracked `crew/roles/archivist.md` and `crew/templates/summary.md`. Ran `git diff --quiet main --` on all 11 named files (`crew/roles/contract-audit.md`, `crew/templates/contract-audit.md`, `crew/roles/architect.md`, `crew/roles/designer.md`, `crew/roles/lead.md`, `src/mcp.rs`, `src/instructions.rs`, `README.md`, `SPEC.md`, `crew/roles/dev.md`, `src/commands.rs`): exit `0`. Verified `/config/workspace/Billet/tmp/b42/` holds `worktree.patch`, `untracked.tar`, `blt-copy.tar`, `b42-only.patch`.
- **README gates (`round-07/handoff.md:102-105`):** Ran in `/config/workspace/Billet-b42`:
  - `cargo fmt --all -- --check`: exit `0`
  - `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit `0`
  - `cargo test --locked -q --lib --test cli`: `11` + `143` passed, exit `0`
  - `cargo +1.89 test --locked -q`: `11` + `0` + `143` + `0` passed, exit `0`
- **D2 & D3 tests (`tests/cli.rs:7381, 11604-12845`):** Read the assertions and ran all 20 archive tests plus `crew_shows_people_only_the_usage_forms` and `crew_review_loop`; all pass (except the unconfirmed refusal-list claim in Finding 2-4 and test gaps in Finding 2-5).
- **Mutants (run in isolated copy `/config/workspace/Billet/tmp/audit-b42-work/repo`, deleted afterwards):**
  - `M1` (contract 1, `crew/bin/crew:1702` drop `--release "$2"`): KILLED by `crew_archives_closed_issue_documents`.
  - `M2a` (contract 2, `crew/bin/crew:1468` drop closed check on start): KILLED by `crew_archive_refuses_open_and_dirty_documents`.
  - `M2b` (contract 2, `crew/bin/crew:1475` drop already-archived skip): KILLED by `crew_archives_closed_issue_documents`.
  - `M2c` (contract 2, `crew/bin/crew:1350-1352` drop dirty/match checks): KILLED by `crew_archive_finish_refuses_bad_summaries`, `crew_archive_refuses_assume_unchanged_edit`, `crew_archive_refuses_deleted_document_directory`.
  - `M2d` (contract 2, `crew/bin/crew:1361` drop upstream ancestor check): KILLED by `crew_archive_refuses_documents_missing_from_upstream`.
  - `M2e` (contract 2 / handoff claim, `crew/bin/crew:1475` skip `archive_clean` on start): SURVIVED (Finding 2-5).
  - `M2f` (contract 2 / D2.3, `crew/bin/crew:1357` skip upstream check on `--finish`): SURVIVED (Finding 2-5).
  - `M3a` (contract 3 / D2, `crew/bin/crew:1439` drop template headings check): KILLED by `crew_archive_finish_refuses_bad_summaries`.
  - `M3b` (contract 3 / D2, `crew/bin/crew:1451` ignore blob hash in `git show` match): KILLED by `crew_archive_finish_refuses_bad_summaries`.
  - `M4` (contract 4, `crew/bin/crew:1540` drop `-- "$@"` path scope in `git add`): KILLED by `crew_archives_closed_issue_documents`.
  - `M5` (contract 5, `crew/bin/crew:1542,1545` trailing period in commit subject): KILLED by `crew_archives_closed_issue_documents`.
  - `M6a` (contract 6, `crew/bin/crew:1771` drop archived branch in `role_status`): KILLED by `crew_archives_closed_issue_documents`.
  - `M6b` (contract 6 / D3, `crew/bin/crew:439` `false && add_document` for `summary.md`): KILLED by `crew_dev_reads_summary_of_reopened_archived_issue`.
  - `M7` (contract 7, `crew/bin/crew:1496` skip rollback in `archive_cleanup`): KILLED by `crew_archive_retries_two_issues_after_commit_failure`.
  - `M8` (contract 8, `crew/SKILL.md:30` drop `` `archive`, ``): KILLED by `crew_shows_people_only_the_usage_forms`.

## Not verified

None.
