# Decision: B18, round 02

## Verdict

changes needed

## Changes

All work stays in the linked worktree `/config/workspace/Billet-b18`
(branch `b18-cli-help`). D1–D8 of round 01 are done; only the three small
changes below remain.

### D1 (P3) Protect the placeholders in the general help's Options section

- Change: add a test that fails when any placeholder in the general help is
  a single letter, in the synopses and in the `Options` block alike. Today
  `command_contract_globals` checks only `help.contains("-p PRIORITY")` and
  `!help.contains("-p N")`, which `-p, --priority N` does not trip.
- Where: `tests/cli.rs` `command_contract_globals` (around 5744-5745);
  `src/commands.rs` `help_text` (Options block) only if the test needs it.
- Done when: both mutants are killed: the Options line back to
  `-p, --priority N   0 (highest) to 4, default 2`, and the status values
  line back to `S                  proposed|open|…`.

### D2 (P3) Make wrapped and tight lines in the general help unambiguous

- Change: in `blt help`, a continuation line of a wrapped synopsis must not
  look like a command line (today `  [--dep ID...]` and
  `  [--number NUMBER]` have the same two-space indent as commands), and a
  description must be separated from its synopsis by at least two spaces
  or go to the next line in the description column (today
  `  defer ID --until DATE | --clear hide an issue until a date` has one
  space, because the synopsis is 33 characters).
- Where: `src/commands.rs` `help_text` (the `line.len() > 80` branch and
  the `<= 34` column rule); `tests/cli.rs` general help checks.
- Done when: `blt help` indents continuation lines deeper than two spaces,
  every command line whose description is on the same line has at least two
  spaces before it, all lines stay within 80 columns, and the general help
  test asserts both properties (a mutant that indents continuations by two
  spaces, and one that allows a 33-character synopsis on the description's
  line with one space, are killed).

### D3 (P3) Wrap the synopsis in the usage hint like the page

- Change: the usage hint on stderr (`command_usage`) prints
  `Usage: blt {syntax}` in one line: 104 columns for `update`, 91 for
  `add`, 85 for `list`. Use the same wrapping as the per-command page
  (`wrap_synopsis`), so both show the synopsis in the same shape within 80
  columns. Update SPEC.md's Command help paragraph if its wording needs it.
- Where: `src/commands.rs` `command_usage`; `tests/cli.rs` (the exact
  stderr expectations, e.g. around 5368 and 5816).
- Done when: `blt update 2>&1 >/dev/null | awk '{ print length }'` prints
  no value over 80; a test asserts for every command that no stderr line of
  its usage hint is longer than 80 columns and that the hint's synopsis
  joins back to `Usage: blt SYNTAX`; the mutant "hint prints the synopsis
  unwrapped" is killed.

Gates in `../Billet-b18` after the last edit: `cargo fmt -- --check`,
`cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`.

## Rejected points

| Point | Reason |
| --- | --- |
| Round-01 D1: hand the round over with `blt-crew dev B18` from the worktree | Dispute accepted. crew fingerprints the main checkout and in the worktree reads its committed `.blt/`; this is the gap B21/B23 address. The lead confirmed the handoff fingerprint with `blt-crew fingerprint` inside `../Billet-b18` (identical). Hand the next round over the same way. |
| Mutant M17 (hint names the first synopsis word instead of the command) survives | Equivalent mutant: every synopsis starts with the command name, so the output cannot differ. |
| `blt CMD --help` / `-h` stderr not asserted empty | Not reproduced: all three forms return the same `CommandOutput::plain`; no plausible mutant in `commands.rs`. |
| `blt dep foo B1 B2` → `issue B1 not found` (exit 1) | Not checked against `main`; subcommand parsing of `dep` is outside B18. Not to be changed here. |

## Decided by the person

None in this round; no point changed the contract or the scope.

## Sources

- `.blt/docs/79e69e/review/round-02/audit-lead.md` (lead-1 → D1, lead-2 →
  D2, lead-3 → D3).
- No other auditor reports existed in this round (`blt-crew status B18`).
- `blt show B18` (description unchanged in this round).
