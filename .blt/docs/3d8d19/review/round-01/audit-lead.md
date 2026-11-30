# Audit: B29, round 01 (lead)

## Verdict

changes needed

## Code state

WARNING: `blt-crew audit B29` reports the code CHANGED since the handoff
(handoff `diff 1420436c0c42`, now `diff 0e0424d46c11`, same HEAD `85142e9`,
untracked unchanged). The fingerprint excludes `.blt/`, so the change is in
tracked code. `README.md`, `tests/cli.rs` and `src/commands.rs` all carry the
mtime 2026-11-30 08:26:15 UTC, 22 minutes after `blt review` (08:04:49 UTC);
`git diff` now shows no change to `src/commands.rs`, so something rewrote
these files after the handoff. The handoff has no `Worktree:` line, so the
code was worked on and is read in the shared main checkout. This audit covers
the tree as it is now.

## Findings

### lead-1 (P2) crew/README.md keeps the person-facing rules twice

- Where: `crew/README.md:27-33` and `crew/README.md:114-120`, `crew/README.md:163-164`
- Problem: Contract 2 requires one source per fact. The new loop section
  states "Start each role in a new session for each round and keep that
  session for the round" (line 27), what `blt-crew status ID` shows and that
  every role ends with the `Next:` line (lines 30-33). "Role details" repeats
  the same `status` description and the `Next:` rule (lines 114-118) and the
  same session sentence verbatim (lines 163-164).
- Reproduce: `grep -n 'new session\|status ID` shows\|Next:` line' crew/README.md`.
- Expected: each of these facts appears once in `crew/README.md`; "Role
  details" keeps only the internals that the loop section does not state.

### lead-2 (P2) README.md repeats crew/README.md in "Optional: blt-crew"

- Where: `README.md:448-482`
- Problem: Contract 2 (one source per fact, nothing in two places). The
  README section restates the crew loop as five numbered steps, what
  `/blt-crew status ID` lists, and a full paragraph on linked worktrees
  (main checkout's registry, `cd ROOT && blt ...`, the recorded worktree and
  fingerprint, `bN-short-slug`, committing `.blt` on `main`), all of which
  `crew/README.md` ("The loop", "Worktrees") already states.
- Reproduce: compare `README.md:452-478` with `crew/README.md:10-63`.
- Expected: the README section says what crew is, that it is optional and
  independent of the binary, how to install it, and links to
  `crew/README.md` for the loop and worktrees, without restating them. Note:
  `tests/cli.rs` (`readme_documents_antigravity_integration_contract`)
  requires the sentence "In Google Antigravity (`agy`), start a role with
  `/blt-crew dev ID`" in `README.md`; adjust that test only as far as the
  sentence moves.

### lead-3 (P2) B29 was worked in the main checkout, not in a linked worktree

- Where: `/config/workspace/Billet` (main checkout, branch `main`); handoff has no `Worktree:`/`Branch:` line
- Problem: AGENTS.md: "Every issue is worked on its own branch in a linked
  worktree next to the main checkout (`../Billet-bN`), created from the
  current `main`". `git worktree list` shows no B29 worktree; the B29 edits
  sit uncommitted on `main` beside other sessions' changes. The code changed
  after the handoff in exactly the files B29 touches, which this isolation
  is meant to prevent.
- Reproduce: `git worktree list`; `git status --short` in the main checkout.
- Expected: B29's changes (`README.md`, `crew/README.md`, `tests/cli.rs`)
  live on branch `b29-...` in `../Billet-b29` created from current `main`,
  the main checkout's working tree no longer carries them, and the next
  handoff, made with `blt-crew dev B29` in that worktree, records
  `Worktree:` and `Branch:`.

### lead-4 (P2) `blt-crew flow` showing only the person's part is not protected by a test

- Where: `tests/cli.rs:6316-6329` (`crew_review_loop`)
- Problem: Contract 3. The test derives the expected `flow` output from the
  README section itself and asserts only the table header, so neither
  "only the person's part" nor the rules the contract names (new session per
  role and round, who closes, what `status` and `flow` show) are checked.
- Reproduce: in a copy of the repository, mutant M3a (delete the
  `## Worktrees` heading line in `crew/README.md`, so `flow` prints the
  worktree internals) and mutant M3b (delete the session/close sentence from
  "The loop") both leave `cargo test --locked --test cli` at 47 passed.
- Expected: a test fails on M3a and on M3b: the `flow` output contains the
  rules the contract names and none of the internals (worktrees, layout,
  install).

### lead-5 (P3) "Role details" sits under "Layout" and "the section above" points nowhere

- Where: `crew/README.md:94-112`, `crew/README.md:101`
- Problem: Contract 3 orders crew's internals after the loop. "### Role
  details" (rounds, roles, splitting, sessions) is nested under "## Layout",
  which is about files. "Layout" says "`blt-crew flow` prints the section
  above", but the section above "Layout" is "Install", not "The loop".
- Reproduce: `grep -n '^#\|section above' crew/README.md`.
- Expected: role details are their own `##` section; the `flow` pointer names
  "The loop" (or a link to it).

### lead-6 (P3) Install shows three unlabeled install commands and repeats the Rust version

- Where: `README.md:14-30`, `README.md:91-96`
- Problem: Contract 1 (a person can start from the basics) and 2. The three
  code blocks no longer say which is for which platform (Homebrew on macOS or
  Linux, the shell installer without Homebrew, PowerShell on Windows); the old
  text did. "Rust 1.89 or newer" is stated both in Install (line 29) and in
  Installation details (line 91).
- Reproduce: `sed -n 12,30p README.md`.
- Expected: each command is labeled with its platform in one short line; the
  Rust version appears once.

### lead-7 (P3) Handoff evidence does not reproduce

- Where: `.blt/docs/3d8d19/review/round-01/handoff.md` "Evidence" and "Checks run"
- Problem: The handoff claims 51 CLI tests for `cargo test --locked --lib
  --test cli` and 50 for `cargo +1.89 test --locked`; on the current tree both
  run 47 CLI tests. The claims were made on a different tree (see Code state)
  and the two counts in the handoff disagree with each other.
- Reproduce: `cargo test --locked 2>&1 | grep '^test result'`.
- Expected: the next handoff's counts match what the gates print on the
  handed-over tree.

## Verified claims

- `README.md` opens with the pitch, `## Install`, `## Quick start`,
  `## Everyday workflow`, then `## Reference` (all reference sections as
  `###`), `## Development`, `## License`: `grep -n '^#' README.md`. Lines
  1-66, each section under about 20 lines.
- Facts dropped from the old README basics (move journal, proposals are not
  work, subtasks follow the parent's approval, discussion folded into the
  description) survive in `SPEC.md:104-112`, `SPEC.md:342`, `SPEC.md:485`,
  `SPEC.md:539` or in "Issue documents"; nothing was lost.
- Quick start is a real form: run in a fresh `git init` directory with
  `target/debug/blt`, every command exits 0 and ends with `closed B1`.
- Links resolve: my own checker (relative paths and heading anchors) over
  `README.md` and `crew/README.md`: 7 local links, 0 broken.
- `crew/bin/crew flow` prints exactly the "The loop" section (diffed against
  an awk extraction: identical); the section has the table, the session
  rule, who closes, and what `status` and `flow` show.
- `tests/cli.rs` change is only the heading level in `check_command_contract`
  (`tests/cli.rs:5788`), matching the moved section.
- Gates on the current tree: `cargo fmt --all -- --check` exit 0;
  `cargo clippy --locked --all-targets -- -D warnings` exit 0;
  `cargo test --locked` and `cargo +1.89 test --locked` exit 0 (11 unit,
  47 CLI, doc-tests).
- Mutants (copy of the repository, `cargo test --locked --test cli`):
  - M1, contract 1: Quick start inserted before Install: survived.
  - M2, contract 2: a registry-lock sentence duplicated into the basics: survived.
  - M3a, contract 3: `## Worktrees` heading removed (internals enter `flow`): survived, lead-4.
  - M3b, contract 3: session and close rule removed from "The loop": survived, lead-4.
  - M3c, contract 3: `flow` awk stops at `^# ` instead of `^## `: killed (1 failed).
  - M4a, contract 4: `blt note ID TEXT [--by NAME]` changed to `[--author NAME]` in the command reference: survived.
  - M4b, contract 4: Quick start `--by agent-1` changed to `--who agent-1`: survived.
  - M4c, contract 4: `(#installation-details)` changed to `(#install-details)`: survived.
  - Survivors M1, M2, M4a, M4b and M4c are put to the person (decision.md).

## Not verified

- Contract 5 (the person reviewed the heading outline before the text was
  moved): not in the code or the issue; the person confirmed it in the lead
  session.
- What rewrote `README.md`, `tests/cli.rs` and `src/commands.rs` at
  08:26:15 UTC. The person says it was another session touching the main
  checkout and that B29's content did not change; I did not reproduce that.
