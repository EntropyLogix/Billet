# Audit: B42, round 01 (lead)

## Verdict

changes needed

## Code state

The `Code:` line from `blt-crew audit B42` reports a fingerprint change since the handoff. The handoff has `diff 4f2b047c215a`; the current worktree has `diff d5d7cf1123ca`. I audited the current worktree as required.

Only the lead report exists. `blt-crew status B42` lists no other auditor report, so there are no other reports to use. Crew cannot see an auditor who has not started.

## Findings

### lead-1 (P2) Closed issues without documents cannot be archived

- Where: `crew/bin/crew:1260-1271`, `archive_check_documents`.
- Problem: A closed issue whose documents directory is absent or has no committed file is refused with `documents of ID have no commit in git history`. The contract requires an archivist to write `summary.md` for each closed issue. The no-commit refusal applies when documents exist and need preservation, not when there are no documents to preserve.
- Reproduce: In a new git repository, run `blt init --no-hooks`, add and close an issue without creating `.blt/docs/KEY/`, commit the registry, then run `blt-crew archive ID`. It exits 2 with `documents of ID have no commit in git history` and does not create `summary.md`.
- Expected: The issue archives, creates `.blt/docs/KEY/summary.md`, and commits only that document path.

### lead-2 (P2) Required archive coverage is missing

- Where: `tests/cli.rs:10538-10600`.
- Problem: The contract requires tests for a document commit not on the upstream and for a commit that changes nothing outside `.blt/docs/KEY/`. The submitted tests cover closed and release archive, open and dirty refusal, repeat archive, and a summary/status check. They contain no upstream or outside-path assertion.
- Reproduce: `rg -n "not on upstream|outside|only.*docs|Archive issue documents" tests/cli.rs` shows no test for either required case. The upstream refusal and outside-path behavior were checked manually during this audit, but no repository test protects them.
- Expected: Add CLI tests that create an upstream, make a document commit absent from that upstream, and assert refusal with documents intact. Add a test with a staged or committed outside path and assert the archive commit changes only `.blt/docs/KEY/`.

## Verified claims

- `cargo test --test cli crew_archive -- --nocapture` passed, with 2 tests.
- `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets`, and `blt check` passed.
- A closed issue with committed documents archived to one `summary.md`; the repeat run reported `already archived` and made no new commit.
- `--release R1` selected and archived the closed issue in the release.
- Open issues and dirty documents were refused with documents intact.
- A document commit absent from `origin/main` was refused with `the document commit of ID is not on upstream origin/main`.
- A no-document closed issue reproduced lead-1.
- The archive commit in a manual fixture contained the summary/removal paths and preserved an outside file.
- Mutant checks in a temporary copy: removing the closed-status guard was killed by `crew_archive_refuses_open_and_dirty_documents`; removing the dirty-document guard was killed by the same test; removing the archived repeat guard was killed by `crew_archives_closed_issue_documents`; removing the upstream guard survived because no repository test exercises that case; replacing the path-limited commit with an ordinary commit survived because no repository test exercises an outside path.

## Not verified

None.
