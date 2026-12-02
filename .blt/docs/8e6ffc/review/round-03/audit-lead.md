# Audit: B52, round 03 (lead)

## Verdict

changes needed (one P2 finding: tests miss exact matching; round-02 D1 is done)

## Code state

`Code:` matches the handoff (HEAD 83699957c133fa3239afbcf8cec260e6ed0476ff diff 88d956f14438 untracked e69de29bb2d1). `git status --short` in the worktree shows only the five changed files of the diff, before and after the audit.

## Findings

### lead-1 (P2) No test checks that the old (or current) line must match exactly; three prefix-match mutants survive

- Where: `src/instructions.rs:36` (`has`), `:51` (removal filter), `:60` (replacement test `body == OLD_LINE`); tests in `tests/cli.rs` `agent_instruction_line_states_preserve_outside_bytes`.
- Problem: SPEC:350-351 says a line counts only when it "equals it exactly" (trailing `\r` ignored). No test has a line that starts with the old or current line and has more text after it. So a prefix match in any of the three places passes all tests. For removal this costs data: `init` would delete a person's own line, for example `OLD extra`.
- Reproduce: in a copy of the worktree, run `cargo test --locked -q --test cli agent_instruction_line_states` with one change at a time; each compiled and passed (0 panics):
  - M7: removal filter `bare(line) != OLD_LINE` changed to `!line.starts_with(OLD_LINE)`.
  - M10: `has` `bare(line) == wanted` changed to `line.starts_with(wanted)`.
  - M11: replacement `body == OLD_LINE` changed to `line.starts_with(OLD_LINE)`.
  The code itself is right today (probe with `target/debug/blt`: `NEW\nOLD extra\n` stays the same after `init`; `OLD extra\n` alone gives `check` exit 1 and `init` appends `NEW`).
- Expected: tests with exact bytes that fail for M7, M10 and M11: a line equal to the old line plus more text is not removed when the current line is present, is not replaced when it is missing (the current line is appended instead, and `check` before `init` reports it missing), and a line equal to the current line plus more text does not count as the current line.

## Verified claims

- Gates (commands run in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (11 + 159 passed, 0 failed).
- Round-02 D1 (read `src/instructions.rs:30-67`): `has`, removal and replacement now all use `split_inclusive('\n')` + `bare`, and `bare` removes one `\n` and then all trailing `\r`. One rule for all three paths: confirmed.
- New tests `tests/cli.rs:2650-2675` (`ag-cr*`, read): six exact-byte cases, `check` clean before and after (`ok` asserts exit 0), second `init` with no change. `OLD\r\r\n` gives `NEW\r\r\n`; `NEW\nOLD\r\r\n` gives `NEW\n`. Matches the round-02 D1 "Done when".
- SPEC:349-367 (read in the diff): says trailing `\r` characters are ignored and `check` and `init` use one rule; removal takes the trailing `\r` characters and `\n`. README:526-529 has no `\r` detail and still matches.
- Probes (temporary Git repositories, `target/debug/blt`; result after `init`, `check` exit before/after): `OLD\r\r\n` gives `NEW\r\r\n` (0/0); `NEW\nOLD\r\r\n` gives `NEW\n` (0/0); `NEW\r\r\r\n` unchanged (0/0); `\r\nOLD\r\n\r\n` gives `\r\nNEW\r\n\r\n` (0/0); `OLD\r` gives `NEW\r` (0/0); `OLD ` (trailing space) is kept (0/0, the new line is also present); `OLD extra\n` gives `OLD extra\n\nNEW\n` (1/0); `NEW\nOLD extra\n` unchanged (0/0).
- Mutants (copy of the worktree in a temporary directory, `cargo test --locked -q --test cli agent_instruction_line_states`):
  - M6: replacement keeps only `\n`, drops the `\r` characters: caught (`tests/cli.rs:2563`).
  - M8: `has` strips only one `\r` (round-02 rule) while `update` strips all: caught (`check` fails).
  - M7, M10, M11 (prefix match): not caught, see lead-1.
- Round-01 and round-02 mutants (M1-M5) were not run again: the removal and replacement code is the same as in round 02 except for `bare`, and the `ag-both*`/`ag-old*` tests are unchanged.
- Points without mutants: SPEC and README text (text, read).

## Not verified

- None.
