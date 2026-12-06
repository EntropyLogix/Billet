# Audit: B98, round 03 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B98` printed `Code: matches the handoff (HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff af55b48774c6 untracked e69de29bb2d1)`. `blt-loop fingerprint` in `/config/workspace/Billet-b98` at the end of this audit printed the same value; `git status --short` shows the same 5 changed files. Read as `git diff HEAD` (no commits over `main`).

## Findings

### lead-1 (P3) No test proves that only the first line that starts with `{` decides

- Where: `loop/bin/loop:4164` (`report_tokens`, `grep -h -m 1`); `tests/cli.rs:21793-21801` (`loop_report_shows_n_a_when_a_subagent_file_is_not_json`); decision `round-02/decision.md` D2 (the person's choice 1 a).
- Problem: the person chose 1 a: the first line that starts with `{` decides, so a large file is not read in full. No test has a file whose first `{` line is not JSON and a later line is. A mutant that reads all lines (choice 1 b, which the person rejected) is not caught.
- Reproduce: in a copy with its own `target/`, remove `-m 1` from `loop/bin/loop:4164`; `cargo test --locked -q --test cli loop_report_`: 17 passed. A probe test `report_with_subagent_file("leadprobe", "{broken\n{\"type\":\"user\"}\n", 0o644)` gives `n/a` x4 on the handoff code and `1 2 3 4` on the mutant (both run).
- Expected: a test with a subagent file whose first line that starts with `{` is not JSON and whose next line is a JSON object asserts `n/a` in the four cells; it fails with `-m 1` removed.

## Verified claims

Gates, run in `/config/workspace/Billet-b98`:

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: 13 and 240 passed, 0 failed, exit 0.

Previous decision (`round-02/decision.md`):

- D1: done. `tests/cli.rs:21788-21791`: mode 000 gives `n/a` x4, mode 644 gives `1 2 3 4` (read; passes in the full run). The handoff "Disputed" point holds (read: an unreadable file gives no `grep` output, so `seen` is empty and the JSON check also gives `n/a`); report 2 ran the mutant with both checks off and it was caught. Mode 000 is also used by tests on `main` (`git show HEAD:tests/cli.rs | grep -c 0o000`: 4), so no new risk for a run as root.
- D2: done, apart from 2-2 and lead-1. Check per file at `loop/bin/loop:4163-4170` (read). README `loop/README.md:344-348` has the rule (read).
- D3: done, apart from 2-1. `$R` from `$all` at `loop/bin/loop:4059` (read); `$roles` still leaves running sessions out of rows and times (`4038`). Report 2 ran the mutant (`$R` from `$roles`): caught.

Contract notes: CA1 (P3) is in handoff "Contract notes" as done in round 01, no change; accepted in round 01 and 02, and nothing about it changed (no change to `design.md` in this round).

Report 2 findings, checked:

- 2-1: confirmed by reading. The `Role` column is as wide as its widest cell, and `Total` (`loop/bin/loop:4254`) is always a row, so it is at least 5 wide; a `dev` row is `dev` and 4 spaces. `tests/cli.rs:21824` looks for `\ndev   02 ` (3 spaces), which no output has.
- 2-2: confirmed by reading `loop/bin/loop:4164` (`'^[[:space:]]*{'`) against README line 345 ("first line that starts with `{`") and the test case `"preamble\n  {\"type\":\"user\"}\n"` (`tests/cli.rs:21800`), which expects `1 2 3 4` for an indented line.

Mutants:

- lead-1: `-m 1` removed: not caught (finding lead-1).
- D1, D2, D3: mutants run by report 2 and the handoff, each caught; not run again.
- No mutant for 2-1 and 2-2: test and text points, shown by reading.

## Not verified

- A real `blt-loop work` run made with this branch, and a real Codex rollout (as in report 2): a `work` run and a Codex session with this branch's script, then `blt-loop report`, would confirm them.
