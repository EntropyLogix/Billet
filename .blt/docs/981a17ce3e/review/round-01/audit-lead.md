# Audit: B224, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD b137fc4 diff 575a781c63fc untracked 45e970ba4061). No other auditor report exists; only the lead audited.

## Findings

### lead-1 (P2) Find in the closing summary has no test

- Kind: normal use
- Where: `src/loop/navigate/brainstorm.rs:168` (`matches`), tests in `tests/cli.rs` (`loop_navigator_brainstorm_*`)
- Problem: contract item 5 says `find` searches the closing summary. Mutant: the summary branch made `false`. All 5 brainstorm tests still pass (5 passed). The handoff claims "summary search" is covered; it is not.
- Reproduce: in a copy, change `.is_some_and(|closed| hit(&closed.summary))` to `.is_some_and(|_closed| false)`; run `cargo test --locked --quiet --test cli loop_navigator_brainstorm`.
- Expected: a test where the search text is only in the closing summary of a closed brainstorm (not in label or body); it finds one row, without the summary. It fails with the mutant.

### lead-2 (P3) Input with CRLF line ends is refused with a wrong message

- Kind: normal use
- Where: `save_text` in `src/loop/navigate/brainstorm.rs:269`
- Problem: text with `\r\n` line ends (a heredoc from a Windows editor) is refused with `the text has no line "## Question".` The line is there, with a CR at its end. The message misleads, and the person cannot see the cause.
- Reproduce: `printf '## Question\r\nq\r\n## Options\r\no\r\n## Choice\r\nc\r\n## Open points\r\nn\r\n## Next\r\nn\r\n' | blt-loop navigate brainstorm crlf --save`; exit 2 with that message.
- Expected: either heading lines with a CR before the line break count as headings (other text kept as given), or the refusal says that lines end with CR. Add a test for the chosen behavior. Nothing is written in both cases.

## Verified claims

- Gates in the worktree: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet`: all pass (14, 75, 815 + 1 ignored, 23).
- Role text: `loop/roles/brainstorm.md` is the same as the design block (diff run, no difference).
- Start, save, list, close, reopen, show, remove, find, `Brainstorms:` line on `navigate`: checked by probe (temporary project, built binary). Save on a later day keeps `Date:` of the first save; save after close makes `-2`; reopen with two closed gives the list and refuses; `reopen ... 2026-12-21-2` works.
- Files: directory named `x.md`, a symlink `.md`: refuse with the "not made by blt-loop" text and name the file; `navigate` still prints `Brainstorms: 3 open`. Hidden `.md` and non-`.md` files are ignored. Missing, empty, whitespace-only and non-UTF-8 input: refused, nothing written (probe; non-UTF-8 by the handoff test).
- Tool failing in the middle: `brainstorm/` made read-only, new save: refusal `cannot write ...`, no file left (checked by a probe).
- Parallel work, submodules, renames of repository, long histories, other OS, case-insensitive file system: not used here, because the notes are plain files under one directory and the tool takes no lock beyond the shared batch (`write_new` for new files); no such system was available. Chapter close, rename and remove are covered by the developer's test and were run.
- Run started again: a repeated save replaces the open text; a repeated start writes nothing (probe, test).
- Mutants (copy in project `tmp/`, tests `loop_navigator_brainstorm`):
  - replace keeps first date → mutated to today: caught.
  - start without chapter check when none open: caught.
  - save without pause check: caught.
  - find without body match: caught.
  - find without summary match: NOT caught (lead-1).
  - close without two-open refusal: caught.
  - Points about text and documents (role text, README, SKILL, navigator line): no mutants, per the rules.

## Not verified

- The new texts in Basic English word by word.
- Behavior on a file system that ignores letter case (the `-2` test uses `exists`); would need such a system.
- NUL bytes in saved text are accepted and kept (the contract keeps other text as given); not judged as a finding.
- Left in the project `tmp/`: `mut/` and `probeBaOQ/`, `probe_path` (my removal was blocked by a safety check). A person can delete them.
