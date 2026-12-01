# Audit: B42, round 02 (lead)

## Verdict

changes needed

## Code state

The handoff fingerprint matches the code. The round-01 changes are in `crew/bin/crew` and `tests/cli.rs`.

## Findings

### lead-1 (P1) Ignored uncommitted documents are deleted

- Where: `crew/bin/crew:1262-1266`
- Problem: The check stops when the documents directory is missing. `git status --porcelain` also hides ignored files. An ignored uncommitted file can be deleted and replaced by the summary.
- Reproduce: Close an issue with a committed `.blt/docs/KEY/old.md`. Ignore `.blt/docs/*/secret.md`. Create `secret.md` without a commit. Run `blt-crew archive ID`. It succeeds, commits the archive, and deletes `secret.md`.
- Expected: Refuse. Keep all documents. Make no archive commit.

### lead-2 (P1) Deleted documents skip the dirty check

- Where: `crew/bin/crew:1262`
- Problem: Removing the documents directory makes the existence check return before Git status runs. The archive then commits deletion of the old documents.
- Reproduce: Close an issue with a committed `.blt/docs/KEY/old.md`. Remove `.blt/docs/KEY/` without a commit. Run `blt-crew archive ID`. It succeeds and commits the deletion with a new summary.
- Expected: Refuse. Keep the directory and its files.

### lead-3 (P2) The summary can miss the work commit

- Where: `crew/bin/crew:1297-1307`
- Problem: The handoff fingerprint records the work commit as `base`. The `base..HEAD` range starts after that commit. The fallback finds only commit messages that contain the issue ID. A normal work commit with another message is missing. A later handoff commit is listed instead.
- Reproduce: Make a work commit with a generic message. Put that commit in `Fingerprint: HEAD` in a handoff. Commit the handoff. Archive the closed issue. The `## Commits` section lists the handoff commit and omits the work commit.
- Expected: List all commits that implement the issue, including the handoff's work commit.

## Verified claims

- D1 passed in `crew_archives_closed_issue_without_documents` (`tests/cli.rs:10596-10627`).
- D2 passed in `crew_archive_refuses_documents_missing_from_upstream` (`tests/cli.rs:10659-10681`) and `crew_archives_closed_issue_documents` (`tests/cli.rs:10547-10592`).
- `crew_archive_refuses_open_and_dirty_documents` passed (`tests/cli.rs:10631-10655`).
- `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, and `cargo test --all-targets` passed. The full suite ran 120 tests.
- Mutants that removed the closed guard, dirty check, upstream check, archive skip, path-only commit, and missing-document allowance were all killed by focused tests.
- A release probe archived only the issue in the requested release. An issue in another release stayed unchanged.
- The summary has the full-document commit and `git show COMMIT:PATH` lines. An issue with no old documents gets only `summary.md`. `blt check` accepts it.

## Not verified

None.
