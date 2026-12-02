# Handoff: B45, round 02

## Summary

Round 02 fixes D0-D3 from `review/round-01/decision.md`. `blt-crew archive`
and `blt-crew audit` with no ID are now refused with their usage; the
no-ID branches are gone. Three agent texts are shorter and clear. The work
sits on the current `main` (with B47).

## Changes

- D0: the worktree `HEAD` is the current `main` (`e66d252`); the work is
  uncommitted on top of it. B45 tests use plain `blt add`; the archive
  audit test makes its proposals with `blt add ... --proposed`.
- D1: `crew/bin/crew`:
  - usage: `blt-crew audit ID...` and `blt-crew archive ID...`;
  - `audit` dispatch refuses no ID with `usage: blt-crew audit ID... or blt-crew audit ID [--extra [N]]` (line 3063);
  - `role_archive_audit`: no-ID branch removed, unused `audit_crew` removed;
  - `role_archive`: no-ID branch removed; no ID or a `--` flag is refused
    with `usage: blt-crew archive ID... or blt-crew archive --finish ID...`
    (line 2067), using `refuse`, so no `Next: ... again` line.
  - Docs: `crew/SKILL.md` (syntax, argument-hint, archivist exception),
    `crew/README.md` (table rows 6 and 7, flow line, archive and audit
    text), `README.md` (archive paragraph).
- D2:
  - `crew/roles/archivist.md:4-5`: "Git keeps the old documents in the
    commit on the `Full documents commit:` line."
  - `crew/bin/crew:2017`: the `(documents of ID)` line under `Read:` is
    printed only when the documents directory holds a file other than
    `summary.md`.
  - `crew/roles/archive-audit.md:12`: "the summary under `Read:`".
- D3: this handoff is in English; the round 01 handoff is not changed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D0 rebase on main | `git merge-base HEAD main` and `git rev-parse main` both print `e66d2528d53e8e5ba50d3f34b241513ce5749ca2` |
| D0 `--approved` only in B47 tests | `git grep -n -- "--approved" -- tests` prints only `tests/cli.rs:4404` and `:4407` (the B47 refusal test) |
| D0 proposals after B47 | `tests/cli.rs:13468-13469` use `--proposed`; `crew_archive_audit_checks_uncommitted_summaries_and_refuses_mixed_states` passes |
| D1 `archive` and `audit` with no ID refused, no file changed | `tests/cli.rs:12679` `crew_archive_and_archive_audit_refuse_no_id`: exit 2, empty stdout, stderr equals the usage line, `archive_snapshot` (HEAD, index, `git status --ignored`), document files and issue files unchanged; one issue has full documents, one an uncommitted `summary.md` |
| D1 usage texts | `tests/cli.rs:7348` (audit usage), `tests/cli.rs:12731` `crew_archive_refuses_release_flag` (archive usage); manual run: `sh crew/bin/crew archive` and `sh crew/bin/crew audit` print the usage and exit 2 |
| D1 no-ID uses removed from tests | the no-ID archive start in `crew_archives_closed_issue_documents`, the no-ID retry in `crew_archive_refusal_names_issues_left`, and the no-ID audit start and refusal in the archive audit test are removed |
| D1 docs | `git grep -n "archive\` with no ID\|audit\` with no ID"` prints only `crew/README.md:430` and `:447`, both "is refused with its usage"; flow rows checked at `tests/cli.rs:7454-7455`; SKILL exception at `tests/cli.rs:11818`; `crew_shows_people_only_the_usage_forms` passes |
| D2 archivist text | `crew/roles/archivist.md:4-5`; read by hand |
| D2 `Read:` without summary-only directory | `tests/cli.rs:13370`: rerun start has no `(documents of`, and has a `git show '<HEAD>:` line |
| D2 archive audit text | `crew/roles/archive-audit.md:12`; read by hand |
| D3 English handoff | this file |

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -q -- -D warnings`: exit 0.
- `cargo test -q`: all pass (`tests/cli.rs`: 157 passed, 0 failed).

## Disputed

- D1 docs: the check in `crew_shows_people_only_the_usage_forms` refuses a
  backticked `blt-crew archive` that is not a usage form. So the docs say
  "`archive` with no ID is refused" and "`audit` with no ID is refused",
  not "`blt-crew archive` with no ID". The meaning is the same.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b45
Branch: b45-archive-issue-documents-locally-without-a-commit
Fingerprint: HEAD e66d2528d53e8e5ba50d3f34b241513ce5749ca2 diff 0a5c1d17b58f untracked c1a07b12b6be
Change: a77e58f41a3596adf497aff7ebeba3a2bf11d14f
