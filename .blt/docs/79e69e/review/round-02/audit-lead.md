# Audit: B18, round 02 (lead)

## Verdict

changes needed

## Code state

crew reports `Code: WARNING: CHANGED since the handoff` for the main
checkout (`diff 87e1fc885478` in the handoff, `diff e69de29bb2d1` now). This
is expected: the code is in the linked worktree `/config/workspace/Billet-b18`
(branch `b18-cli-help`), while crew fingerprints the main checkout (the gap
B21/B23 address). I ran `blt-crew fingerprint` inside `../Billet-b18`; it
prints `HEAD e17d887043eba2bdb196cc7477d652f197679d90 diff 87e1fc885478
untracked e69de29bb2d1`, identical to the handoff. I audited the code in
`../Billet-b18` as it is now.

## Findings

### lead-1 (P3) Placeholders in the general help's Options section are not protected

- Where: `tests/cli.rs:5744-5745` (`command_contract_globals`);
  `src/commands.rs` `help_text` (the `Options` block).
- Problem: the contract asks for self-describing placeholders in the general
  help too. The only checks are `help.contains("-p PRIORITY")` (satisfied by
  any synopsis) and `!help.contains("-p N")`, which `-p, --priority N` does
  not contain. Two mutants survive the full suite: the Options line back to
  `-p, --priority N   0 (highest) to 4, default 2`, and `STATUS` back to `S`
  in the status values line.
- Reproduce: in a copy, apply either mutant to `help_text` and run
  `cargo test --locked`: exit 0.
- Expected: a test fails when any placeholder in the general help (synopses
  and the Options block) is a single letter; both mutants are killed.

### lead-2 (P3) General help layout after the longer placeholders

- Where: `src/commands.rs` `help_text` (the `line.len() > 80` branch and the
  `<= 34` column rule).
- Problem: with the new placeholders, `add` and `update` wrap, and their
  continuation lines (`  [--dep ID...]`, `  [--number NUMBER]`) are indented
  by the same two spaces as command lines, so they read as commands of their
  own. `  defer ID --until DATE | --clear` is now 33 characters, so its
  description follows after a single space:
  `defer ID --until DATE | --clear hide an issue until a date`, which reads
  as if `--clear hide` belonged together. Neither layout existed on `main`.
- Reproduce: `blt help` in `../Billet-b18` (Create and edit group).
- Expected: a continuation line is visibly distinct from a command line
  (indented deeper than two spaces), and a description is separated from its
  synopsis by at least two spaces or moved to the next line in the
  description column; the general help test asserts both.

### lead-3 (P3) The usage hint prints the synopsis unwrapped

- Where: `src/commands.rs` `command_usage`; `tests/cli.rs:5816`.
- Problem: the per-command page wraps the synopsis at 80 columns (D8), but
  the usage hint on stderr prints `Usage: blt {syntax}` in one line: 104
  columns for `update`, 91 for `add`, 85 for `list`. SPEC.md says help text
  has no line over 80 columns; the hint is the same synopsis shown twice in
  two shapes.
- Reproduce: `blt update 2>&1 >/dev/null | awk '{ print length }'` →
  `23 104 22`.
- Expected: the hint's synopsis uses the same wrapping as the page, no
  stderr line of a usage hint is longer than 80 columns, and a test asserts
  this for every command.

## Verified claims

Gates, run by me in `../Billet-b18`: `cargo fmt -- --check` exit 0,
`cargo clippy --locked --all-targets -- -D warnings` exit 0,
`cargo test --locked` exit 0 (11 + 45 passed, 0 failed).

Previous decision (round 01):

| Item | Result | Evidence |
| --- | --- | --- |
| D1 | done, except the handover by `blt-crew dev B18` | `git worktree list` shows `/config/workspace/Billet-b18 e17d887 [b18-cli-help]`; merge-base with `main` = `git rev-parse main` = `e17d887…`; `/tmp/Billet-B18` does not exist; no `dev/b18*` branch. The dispute is valid: crew fingerprints the main checkout (see Code state); the fingerprint taken in the worktree matches. |
| D2 | done | Probe: `blt add -- --help` → B1 titled `--help`; `blt note B1 -- -h` → `noted B1`; `blt add y --body --help` → B2 with JSON body `"--help"`; `blt update B1 --title -h` → title `-h`; `blt update -h` prints the page. Mutants M10, M11, M12, M15 killed (below). |
| D3 | done | `blt help update`, `help defer`, `help list` read; placeholders taken from the synopsis by `synopsis_placeholder`; asserted at `tests/cli.rs:5446-5449` and `5458-5501`. |
| D4 | done | `command_examples` and `option_description` panic on a missing entry (read in `src/commands.rs`); option descriptions read on the pages; `mcp` example is `blt mcp`. |
| D5 | done | `blt help approve` / `blt help revise` show both sentences; asserted at `tests/cli.rs:5772-5781`; M9, M16 killed. |
| D6 | done | SPEC.md Help text + Command help + two acceptance items, README.md:222-223, TESTING.md Commands row read in the diff; README asserted at `tests/cli.rs:5765-5771`. |
| D7 | done | `blt help update x` → exit 2, empty stdout, `blt: unexpected argument x; try \`blt help update\``; M13 killed. |
| D8 | done for the page | every page line ≤ 80 (`tests/cli.rs:5432-5436`); M14 killed. The hint on stderr is not wrapped: lead-3. |

Contract points, probes:

- Three forms print the same page on stdout with exit 0: probed for
  `update`; every command listed in the general help has a page (looped over
  all command lines of `blt help`, none failed).
- Usage error: `blt update`, `blt add`, `blt note`, `blt show`,
  `blt approve`, `blt dep`, `blt list --bogus`, `blt --json update B1` print
  the error, `Usage: blt …` and `See 'blt help CMD'.` on stderr, exit 2,
  empty stdout.
- `blt help nope` → exit 2, `blt: unknown command nope; try \`blt --help\``.
- General help ends with `For command options and examples, run: blt help
  CMD` before the Options block.

Mutants (each applied alone to `src/commands.rs` in a scratch copy, full
`cargo test --locked`):

| Mutant | Contract point | Result |
| --- | --- | --- |
| M1 `help CMD` returns the general help | three forms, same page | killed (`tests/cli.rs:5427`) |
| M2 `asks_for_help` matches only `--help` | `-h` form | killed (`tests/cli.rs:85`) |
| M3 hint without `See 'blt help CMD'.` | usage hint | killed (`tests/cli.rs:5540`) |
| M4 hint added to non-usage errors too (code check dropped) | hint only for usage errors | killed (`tests/cli.rs:5012`) |
| M5 Options `-p, --priority N` | placeholders in general help | **survived** → lead-1 |
| M6 Options `S` instead of `STATUS` | placeholders in general help | **survived** → lead-1 |
| M7 `help UNKNOWN` prints the general help, exit 0 | unknown command exit 2 | killed (`tests/cli.rs:5760`) |
| M8 pointer to `blt help CMD` removed | general help mentions it | killed (`tests/cli.rs:5743`) |
| M9 approve sentence says `open` subtask | approve sentence | killed (`tests/cli.rs:5780`) |
| M10 option values not skipped in `asks_for_help` | D2 values stay text | killed (`tests/cli.rs:2433`) |
| M11 `--` does not stop `asks_for_help` | D2 after `--` | killed (`tests/cli.rs:2433`) |
| M12 MCP calls `run_inner` with `cli = true` | D2 MCP never returns the page | killed (`tests/cli.rs:2433`) |
| M13 extra-argument check disabled | D7 | killed (`tests/cli.rs:5760`) |
| M14 wrap width 90 | D8 | killed (`tests/cli.rs:5432`) |
| M15 `Many` options' value not skipped | D2 `--dep -h` | killed (`tests/cli.rs:2777`) |
| M16 revise sentence drops "or in review" | revise sentence | killed (`tests/cli.rs:5780`) |
| M17 hint names the first synopsis word instead of `spec.name` | hint names the command | survived, equivalent: every synopsis starts with the command name, so the output is identical; not a finding |

The scratch copy was deleted afterwards; the shared tree was not changed.

## Not verified

- That `blt CMD --help` and `blt CMD -h` write nothing to stderr: the test
  checks stderr only for `blt help CMD` (`ok()` at `tests/cli.rs:83` checks
  only the exit code). The code returns all three through the same
  `CommandOutput::plain`, so I saw no way they could differ; a mutant would
  need a change outside `commands.rs`.
- `blt dep foo B1 B2` reports `issue B1 not found` (exit 1) instead of a
  usage error for the unknown subcommand. I did not check whether `main`
  behaves the same; if it does, it is outside B18.
