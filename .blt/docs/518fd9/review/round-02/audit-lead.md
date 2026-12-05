# Audit: B91, round 02 (lead)

## Verdict

accepted: no findings.

## Code state

`Code:` matches the handoff (HEAD d737c68607265551ea34715e620eb138a3b718dd diff edbc110731e6 untracked e69de29bb2d1). Worktree `/config/workspace/Billet-b91`: only `loop/README.md`, `loop/bin/loop`, `tests/cli.rs` changed (`git status --short`). Read as `git diff main`.

## Findings

None.

## Verified claims

Gates (run by me in the worktree):

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -q -- -D warnings`: exit 0.
- `cargo test -q`: exit 0; cli 214 passed, 0 failed.

Previous decision (round 01):

- D1: done. Code: `loop/bin/loop` `archive_one` adds a not-closed ID to `archive_order`; `archive_left` reads `archive_order`. Test `tests/cli.rs:17462-17464` asserts `issues left: {x} {a}` for `archive --finish X A`, A edited, and `tests/cli.rs:17454-17456` the old `Next:` line. Probe: `archive B1 B999` (B1 open) gives `issues left: B1 B999` and the old `Next:`; `archive B999 B1` gives `issues left: B999 B1`.
- D2: done. Code: `loop/bin/loop:2005` `archive_hint=$archive_open_text` when no ID is left. Test `tests/cli.rs:17434` asserts `Next: {y} is claimed`; next asserts give `Next: {x} is open, {y} is claimed` and `issues left: {x} {y}`. README paragraph (`loop/README.md:675-680`) says the same, example `Next: B90 is open`.

Contract points:

- Point 1: probes in a temp registry with the worktree's `loop/bin/loop`: `archive B2 B1` (B2 closed, B1 open) gives `Next: blt-loop archive B2 (B1 is open; archive it after it is closed)`; `archive B1` gives `Next: B1 is open`; `archive B1 B3` (B3 proposed) gives `Next: B1 is open, B3 is proposed`; `archive 1 b2 B1` gives `Next: blt-loop archive b2 (B1 is open; ...)` (one entry for B1). Exit 2 in all; `git status` clean after.
- Point 2: the test runs every case for `archive` and `archive --finish`, and checks the snapshot and `summary.md` do not change.
- Point 3: probes `archive B1 B999`, `archive --finish B3 B4` (B4 has no summary) and `archive B1 B2 ''` keep `Next: a person fixes the cause, then runs ... again`.
- Point 4: test covers one (`a x b`), some (`x a y b`, `x a x`) and all (`y`, `x y`) not closed. New text is short Basic English: "X is open", "archive it after it is closed", "archive them after they are closed".
- Contract notes: the handoff header has none; nothing to check.

Mutants (copy of the worktree in a temp directory; only `loop_archive_next_names_command_without_issues_not_closed` run; file restored after each):

| Point | Mutant | Result |
| --- | --- | --- |
| 1 | not-closed IDs stay in the command (condition on `archive_dropped` removed, line 2678) | caught, `tests/cli.rs:17412` |
| 1 | `archive_dropped=yes` removed for a not-closed ID | caught, `tests/cli.rs:17412` |
| D2 | no ID left also gets "; archive it after it is closed" (line 2005) | caught, `tests/cli.rs:17434` |
| 2 | `--finish` skips the not-closed refusal (line 2681) | caught, `tests/cli.rs:16757` |
| 3 / 1 | refuse with the not-closed `Next:` as soon as a later closed ID is checked | caught, `tests/cli.rs:17412` |
| D1 | not-closed ID not added to `archive_order` | caught, `tests/cli.rs:17441` (`issues left:` empty) |

No mutants for README text and Basic English: text points, checked by reading.

Seen, no finding:

- A closed ID given twice stays twice in the command (`archive B2 B1 B2` gives `blt-loop archive B2 B2 (...)`): rejected in round 01 decision.
- Statuses print as stored (`B3 is proposed`); the old refusal line used the same form.

## Not verified

None.
