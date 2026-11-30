# Audit: B18, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-crew` reported `Code: WARNING: CHANGED since the handoff` (handoff HEAD
82dd4dd, diff b1182bfb93cc; now HEAD e17d887, no diff). Crew computed the
fingerprint in the main checkout, but the handoff says the work is in the
linked worktree `/tmp/Billet-B18` (branch `dev/b18-cli-help`, HEAD 82dd4dd,
uncommitted changes in `src/commands.rs` and `tests/cli.rs`). I audited the
code in that worktree as it is now. Its base 82dd4dd is behind `main`
(e17d887); the diff applies cleanly to `main` (`git apply --3way` in a
scratch clone) and there `cargo test --locked` (11 + 45 tests) and
`cargo clippy --locked --all-targets -- -D warnings` pass. See lead-6.

## Findings

### lead-1 (P1) `--help` and `-h` as text are swallowed by the help page, in the CLI and in MCP

- Where: `src/commands.rs` in `run_inner`, the check
  `tail.iter().any(|arg| matches!(arg.as_str(), "--help" | "-h"))`
  (worktree `/tmp/Billet-B18`).
- Problem: any argument equal to `--help` or `-h` anywhere after the
  command prints the page and exits 0, even after `--`, as an option value,
  or as a text field passed through MCP (which builds `... -- TEXT`). The
  command does not run and no error is reported. SPEC.md (MCP server) says
  "a text value that looks like an option (a title `--force`) is still
  text", and `--` stops option parsing (README). The issue puts MCP out of
  scope, but MCP behaviour changed.
- Reproduce (probe, built binary): in a fresh registry
  `blt add -- --help` prints the add page, exit 0, no issue created
  (base binary built from 82dd4dd: creates `B1`). `blt note B1 -- -h` prints
  the note page (base: `noted B1`). `blt add y --body --help` prints the
  page. MCP `tools/call` `add` with `{"title":"--help"}` returns the add
  page as a non-error result and creates no issue; `note` with
  `{"id":"B1","text":"-h"}` likewise.
- Expected: `--help`/`-h` print the page only when they stand as an option
  of the CLI command (before `--`, not as the value of an option); text
  after `--`, option values, and every MCP call behave exactly as before
  B18. Tests cover `add -- --help`, `note ID -- -h`, an option value
  `--help`, and the MCP `add` title `--help`.

### lead-2 (P2) Option lines of per-command pages use placeholders that are not self-describing and contradict the synopsis

- Where: `src/commands.rs` `option_placeholder` / `option_label` (derive
  the placeholder from `ArgSpec::name`).
- Problem: the same page shows different placeholders for one option, and
  some are not self-describing: `note` shows `--by NAME` in the synopsis and
  `--by BY` in Options; `add` `--parent ID` vs `--parent PARENT`, `--dep
  ID...` vs `--dep DEP...`; `list` `--markdown FILE` vs `--markdown
  MARKDOWN` (whose description then says "write ... to FILE"). The issue
  requires self-describing placeholders in the per-command help too.
- Reproduce: `blt help note`, `blt help add`, `blt help list`. Mutants: the
  `list` synopsis back to `--status S` survived the suite; every option
  line rendered as `--opt N` survived the suite.
- Expected: each option line uses the same self-describing placeholder as
  the synopsis. A test fails when a synopsis or option line uses a
  one-letter placeholder (both mutants above are killed) and when an option
  line's placeholder differs from the synopsis.

### lead-3 (P2) The test does not stop a command from shipping without real examples and option descriptions

- Where: `src/commands.rs` `command_examples` (fallback
  `_ => ["blt", "blt"]`) and `option_description` (fallback
  `_ => arg.name.replace('_', " ")`); `tests/cli.rs` `check_command_contract`
  only checks that `Options:` and `Examples:` occur.
- Problem: a new command gets a page with the examples `blt` / `blt` and
  options described by their own names, and the test passes, so the
  requirement "a test enforces this so new commands cannot ship without
  one" is not met. Existing pages already show placeholder descriptions:
  `update` `--title TITLE  title`, `--release RELEASE  release`,
  `--number NUMBER  number`; `list` `--release RELEASE  release`. The `mcp`
  example `blt mcp --help` now prints the help page, so it is not an
  example of running `mcp`.
- Reproduce: mutant renaming the `"update"` arm of `command_examples` (so
  `update` falls back to `blt`/`blt`) survived the suite; mutant dropping
  the `priority` line from every page survived the suite. `blt help update`
  shows the descriptions above.
- Expected: no silent fallback; a command or option without its own
  examples or description fails the suite. The test checks that every
  example of a page starts with `blt NAME` and that every CLI option of the
  command's `args` has a line on its page (both mutants killed). Option
  descriptions say what the option does.

### lead-4 (P2) SPEC.md and README.md do not describe the new behaviour

- Where: `SPEC.md:475-481` (Help text), `SPEC.md:595-596` (acceptance list),
  `README.md:220-221`; the diff touches only `src/commands.rs` and
  `tests/cli.rs`.
- Problem: TESTING.md says tests protect the contract in SPEC.md, but SPEC.md
  has no per-command help, no usage hint on usage errors, and no
  `blt help UNKNOWN`; README.md still says only that `blt help` prints the
  grouped summary. The byte-for-byte check of the general help was removed
  without a SPEC statement replacing it.
- Reproduce: `git -C /tmp/Billet-B18 diff --stat`; `grep -n help SPEC.md
  README.md`.
- Expected: SPEC.md states the per-command page (three forms, stdout, exit
  0), the usage hint on stderr with exit 2, `help UNKNOWN` with exit 2, and
  the general help mentioning `blt help CMD`, with matching acceptance
  items; README.md mentions `blt help CMD` and `CMD --help`.

### lead-5 (P3) `blt help CMD` accepts and ignores extra arguments

- Where: `src/commands.rs` `run_inner`, the `"help"` arm reads only
  `args.get(i + 1)`.
- Problem: `blt help update extra junk` prints the update page with exit 0;
  commands otherwise refuse unexpected arguments with exit 2.
- Reproduce: `blt help update extra junk; echo $?` → page, `0`.
- Expected: extra arguments after `help CMD` are a usage error (exit 2), or
  the behaviour is stated in SPEC.md; a test covers it.

### lead-6 (P3) The work is not in a worktree from current `main` as AGENTS.md requires

- Where: worktree `/tmp/Billet-B18`, branch `dev/b18-cli-help` at 82dd4dd.
- Problem: AGENTS.md requires `../Billet-bN` created from current `main`
  and no files in `/tmp`. The base is behind `main`, and crew in the main
  checkout cannot match the handoff fingerprint (the `Code:` warning above).
- Reproduce: `git worktree list`; `git -C /tmp/Billet-B18 merge-base HEAD
  main` → 82dd4dd while `main` is e17d887.
- Expected: the work lives in `../Billet-b18` on a branch rebased on
  current `main`; gates pass there; the next handoff names that worktree.

### lead-7 (P3) Per-command synopsis lines exceed 80 columns

- Where: `src/commands.rs` `command_help`.
- Problem: the general help wraps long synopses at 80 columns, the
  per-command page does not: `blt help update` has a 104-column `Usage:`
  line, `blt help add` 91, `blt help list` 85.
- Reproduce: `blt help update | awk '{ print length }'`.
- Expected: per-command pages follow the same 80-column limit as the
  general help, with a test.

## Verified claims

Gates (run in `/tmp/Billet-B18`): `cargo fmt -- --check` passes,
`cargo clippy --locked --all-targets -- -D warnings` passes,
`cargo test --locked` passes (11 library + 42 CLI tests). On `main` + the
diff (scratch clone): tests (11 + 45) and clippy pass.

Mutants (in a copy of the worktree in a scratch directory, deleted after):

| Contract point | Mutant | Result |
| --- | --- | --- |
| Three help forms | `CMD -h` not recognised | killed |
| Page has examples | `update` falls back to `blt`/`blt` | survived (lead-3) |
| Page has one line per option | `priority` line dropped from all pages | survived (lead-3) |
| Usage hint | `See 'blt help CMD'.` dropped | killed |
| Usage hint, exit 2 | exit code of hinted errors changed to 1 | killed |
| Usage hint on `--json` refusal | hint dropped for that path | killed |
| Self-describing placeholders | `update --title T` | killed (hard-coded update line in `command_contract_globals`) |
| Self-describing placeholders | `list --status S` | survived (lead-2) |
| Self-describing placeholders | option lines as `--opt N` | survived (lead-2) |
| `help UNKNOWN` exit 2 | prints general help with exit 0 | killed |
| Every command in general help | `release` omitted from general help | killed |
| General help mentions `blt help CMD` | sentence reworded | killed |
| MCP unchanged | usage hint added to MCP errors | killed |

Probes (built binary in a scratch registry): `blt help update`,
`blt update --help`, `blt update -h` give identical stdout, exit 0, empty
stderr; `blt update` prints `blt: expected update ID`, the update synopsis
and `See 'blt help update'.` on stderr, exit 2; `blt help nope` exits 2 with
`blt: unknown command nope; try \`blt --help\``; non-usage errors (missing
registry, `show B99`, claiming a claimed issue) exit 1 without the hint;
`blt --json help ready` prints the page; the general help mentions
`blt help CMD` and fits 80 columns (asserted in `command_contract_globals`).

## Not verified

- The issue note (B20) says the `approve` and `revise` pages should mention
  that they cascade to subtasks. On `main` the `approve` description is
  still `proposed -> open`; whether the pages must say this is outside the
  description and is left to the person.
