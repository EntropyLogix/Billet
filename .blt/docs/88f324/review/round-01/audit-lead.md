# Audit: B45, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 26b362600dd3, diff f7135a0cd7c4, untracked b0b94c814307). Audited in `/config/workspace/Billet-b45` as the diff against `main` at 26b3626 plus changes not committed. `main` has moved since (B47: `crew/bin/crew`, `crew/roles/*.md`, `tests/cli.rs`), so the closer's rebase may conflict.

## Findings

### lead-1 (P2) `blt-crew archive` with no ID also takes closed issues that have no documents

- Where: `crew/bin/crew:2113-2131` (`role_archive`, no-ID branch).
- Problem: the no-ID branch takes every closed issue whose directory is not summary-only, so also issues with no documents directory. For these issues `status` says `Next: none` (`archive_next`, `crew/bin/crew:1411-1429`, state `none`), so the two outputs disagree. In the real registry this is 13 closed issues with no documents, against 3 with full documents; the archivist would write 16 summaries and make 13 new documents directories.
- Reproduce: in a new repository, close B1 and B3 with a `design.md` each and B2 with no documents, commit, run `blt-crew archive`: `Issues: B2 B1 B3`. `blt-crew status B2` ends with `Next: none`. After B1 and B3 are archived, `blt-crew archive` gives `Issues: B2`.
- Expected: `blt-crew archive` with no ID takes only closed issues with full documents (the issues whose `Next:` is `optional: blt-crew archive ID`). `blt-crew archive ID` for a named issue with no documents keeps working.

### lead-2 (P3) Three agent texts are not clear or not short

- Where and problem:
  - `crew/roles/archivist.md:4-5`: "Git keeps them in the `Full documents commit:`." names a header label as if it were a commit. The old text said "the commit on the `Full documents commit:` line".
  - `crew/bin/crew:2046`: on a new run over an uncommitted summary, `Read:` still prints `.blt/docs/KEY/ (documents of ID)`, but that directory holds only `summary.md`; the old documents are only in the `git show` lines.
  - `crew/roles/archive-audit.md:12`: `.blt/docs/KEY/summary.md` uses `KEY`, which the role does not define; the header already prints each summary path under `Read:`.
- Reproduce: read the lines; for the second, run `blt-crew archive ID` after `--finish` and before the commit.
- Expected: short, simple Basic English with one meaning (the person's rule in this session and AGENTS.md): name "the commit on the `Full documents commit:` line"; do not list a documents directory that holds only `summary.md` as old documents; point to "the summary under `Read:`".

## Verified claims

- Gates in the worktree: `sh -n crew/bin/crew` ok; `cargo fmt --check` exit 0; `cargo clippy -q --locked --all-targets -- -D warnings` exit 0; `cargo test -q --locked`: 11 + 156 passed, 0 failed.
- Item 1 (archive): probe in a new repository with B45's `blt` and `crew`: `archive --finish B1 B3` prints `B1: archived`, `B3: archived` and `Next: blt-crew close B1 B3, optionally after blt-crew audit B1 B3`; `git log` shows no new commit; the old files are deleted in the working tree, `summary.md` is untracked, and each issue file has the `archivist` note. A new `archive B1` over the uncommitted summary starts again with the `git show` lines from HEAD. `grep -n "upstream\|@{u}" crew/bin/crew` gives nothing. `--release` is gone from usage, SKILL.md and both READMEs.
- Item 2 (close): `close B1 B3` makes one `Archive issue documents` commit with only the two documents directories and the two issue files, prints the `changes needed` warning for B1, and ends with `Next: none`. A file staged before `close` stays staged and is not in the commit. `close B1 B2` (B2 has no summary) is refused with `Next: none`.
- Item 3 (archive audit): `blt-crew audit` with no ID takes B1 and B3, prints `Write: no file` and one `note ... --by archive-auditor` line per issue. `crew/roles/archive-audit.md` asks for the checks of the contract and the note verdicts.
- Item 4 (`Next:`): probe gives `close B1, optionally after audit B1` after `--finish`; `archive B1 (or change summary.md by hand), then close B1` after `changes needed`; `close B3` after `no findings`; `none` after the commit.
- Item 5: README release checklist not changed; release text about archive removed; `crew/README.md` describes archive as its own step.
- Mutants (copy in a temporary directory, tests `archive` and `crew_closer`, 60 tests; unchanged copy passes):
  - `changes needed` note ignored in `archive_next`: caught (1 failed).
  - issue files left out of the archive commit: caught (3 failed).
  - no `archivist` note in `--finish`: caught (4 failed).
  - no check that documents match HEAD (`archive_documents_match` in `archive_check_documents`): caught (1 failed).
  - no-ID archive also takes issues with an uncommitted summary: caught (1 failed).
  - no `changes needed` warning in `close`: caught (1 failed).
- Text points (usage, README, crew/README, SKILL.md, role files): read in the diff; no mutants.

## Not verified

- A manual `git commit` of the archive: crew reads the state from HEAD (`archive_head_summary_only`); covered by `tests/cli.rs:13533`, not probed by hand.
- `close ID` on an issue already archived and committed says "the last decision (round 00) is not accepted: missing" with `Next: none`. The message is old behaviour for closed issues without rounds; not checked against the contract.
