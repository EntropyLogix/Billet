# Audit: B42, round 07 (lead)

## Verdict

changes needed

## Code state

Crew reports that the code matches the handoff: `HEAD 33a8d7949462c67ce9a4754c5c8fcfe005dae3f diff 14ace37a329a untracked 0a1044110251` in `/config/workspace/Billet-b42`.

## Findings

### lead-1 (P1) Path comparison breaks archived summaries in quoted Git paths

- Where: `crew/bin/crew:1369-1374`, `archive_documents_match`.
- Problem: `git ls-tree --name-only` uses Git's C-quoted output. With a non-ASCII, quote, or backslash path, the saved `summary.md` path is quoted or escaped. The skip comparison misses it, so a valid `--finish` run can refuse clean documents.
- Reproduce: Use a registry below a directory such as `répertoire`, commit an old document and a tracked `summary.md`, start the archive role, replace the summary with a valid one, and run `archive --finish`. It refuses with `documents ... have changes other than summary.md`.
- Expected: Compare path bytes safely and accept the valid summary.

### lead-2 (P2) Invalid shell quoting is accepted in a `git show` line

- Where: `crew/bin/crew:1415-1420`, `archive_shown`.
- Problem: The parser accepts a raw single quote inside a single-quoted object. Git resolves the object, so finish accepts a line that fails when the person runs it through `sh`.
- Reproduce: Use an old document named `notes with space's.md` and put `git show '<COMMIT>:.blt/docs/<KEY>/notes with space's.md'` in the summary. Finish archives the issue although the command has an unterminated shell quote.
- Expected: Reject malformed quoting. Every accepted `git show` line must run in a POSIX shell and return the saved bytes.

### lead-3 (P2) Archivist commands lose `BLT_DIR`

- Where: `crew/bin/crew:1655`, `role_archive`, and `crew/bin/crew:1689-1693`, `role_archive`.
- Problem: When `BLT_DIR` names the registry, `Read:` includes it but `Finish:` and refusal `Next:` do not. The printed command can inspect another registry or fail to find one.
- Reproduce: Run the archive role with `BLT_DIR=/path/to/registry/.blt` from another checkout. The output prints a bare `Finish: blt-crew archive --finish ...` and a bare `Next:` command.
- Expected: Include the resolved `BLT_DIR` in every printed finish and retry command.

### lead-4 (P2) Early refusals do not list issues left

- Where: `crew/bin/crew:1331-1335`, `archive_refuse`, and `crew/bin/crew:1468-1486`, `archive_one`.
- Problem: Refusals during candidate checks exit before the common message that names issues left. Contract point 7 requires this for every failed step.
- Reproduce: Run `archive --finish B2 B3` with a valid summary only for B2 and a missing summary for B3. The error names B3 but does not state that no issue was archived or list the issues left.
- Expected: Every refusal says which issues are done or left and gives the exact next command.

### lead-5 (P2) Required contract mutants have no test protection

- Where: `tests/cli.rs` archive tests.
- Problem: The archive suite does not kill a mutant that skips the clean-document check for a summary-only directory on start, or a mutant that skips the upstream check on `--finish`. The implementation must keep both checks protected by tests.
- Reproduce: In an isolated copy, skip `archive_clean` in the start path or return before the upstream check when `archive_skip=yes`. The archive tests still pass.
- Expected: Add tests for an edited or uncommitted summary-only directory and for a finish whose document commit is not on the upstream. Each mutant must fail.

### lead-6 (P3) Summary heading validation allows forbidden headings

- Where: `crew/bin/crew:1439-1444`, `archive_summary_problem`, and `crew/roles/archivist.md:17-18`.
- Problem: The checker only finds the template headings as a subsequence. It accepts a wrong leading title or extra headings even though the role says the first heading and complete heading order are fixed.
- Reproduce: Add `# Wrong Title` before the template and `## Extra section` after it, while keeping valid `git show` lines. Finish succeeds.
- Expected: Require the exact template headings in order and reject extra headings.

### lead-7 (P2) No warning exists for summaries larger than 3072 bytes

- Where: `crew/bin/crew` archive start and finish paths. No 3072-byte check or warning exists.
- Problem: The updated contract requires a warning while allowing the archive to continue. The current implementation gives neither warning nor size check.
- Reproduce: Finish a valid archive with a `summary.md` larger than 3072 bytes. The command succeeds without a warning.
- Expected: Emit a warning for the large summary, continue successfully, and add the required regression test.

### lead-8 (P3) The archivist exception omits the release form

- Where: `crew/SKILL.md:35-36`.
- Problem: The exception names only `blt-crew archive ID...`, although the role also starts from `blt-crew archive --release NAME`.
- Expected: Document both entry forms and the printed finish command.

### lead-9 (P3) Archive documentation splits the closer section

- Where: `crew/README.md:369-392`.
- Problem: The archive paragraph is inserted inside the closer section, which makes the workflow description harder to follow.
- Expected: Place the archivist paragraph after the closer section while keeping the archive step and layout details.

### lead-10 (P3) Archived status findings are outside this contract

- Source: report 2, finding 2-7.
- Verdict: false alarm. The contract requires `status ID` to show the archived state and summary. It does not specify `Next: none` or the output of `status ID ROUND`; no change is required for those outputs.

## Verified claims

- The code fingerprint matches the handoff.
- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked --lib --test cli` passed with 11 library and 143 CLI tests.
- `cargo +1.89 test --locked` passed with 11 library, 143 CLI, and zero doctests.
- `sh -n crew/bin/crew` passed.
- The 20 archive tests passed, including archive scope, rollback, hooks, upstream start refusal, summary validation, release lookup, aliases, nested registries, and reopened issues.
- In an isolated copy, removing both closed-issue checks was killed by `crew_archive_finish_refuses_bad_summaries`.
- In an isolated copy, removing both summary validation calls was killed by `crew_archive_finish_refuses_bad_summaries`.
- In an isolated copy, the summary-path and commit-scope checks described in the handoff were exercised by the archive tests. The two missing mutants are recorded in lead-5.
- Report 2 was read after it became available. Findings 2-1 through 2-6 and 2-8 are confirmed by the code and reproductions above. Finding 2-7 is a false alarm because it adds behavior outside the contract.

## Not verified

None.
