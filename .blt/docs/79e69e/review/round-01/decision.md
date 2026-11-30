# Decision: B18, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Move the work to `../Billet-b18` on current `main`

- Change: first, move the B18 work out of `/tmp/Billet-B18` into a linked
  worktree `../Billet-b18` (next to the main checkout) on a branch created
  from or rebased on current `main` (which contains B20), as AGENTS.md
  requires. Do the remaining changes there. Hand the round over from that
  worktree with `blt-crew dev B18` so the handoff names it and carries its
  fingerprint.
- Where: worktree `/tmp/Billet-B18`, branch `dev/b18-cli-help` (base 82dd4dd,
  behind `main`).
- Done when: `git worktree list` shows `../Billet-b18`, its merge-base with
  `main` is the current `main` HEAD, nothing for B18 remains in `/tmp`, and
  `cargo fmt -- --check`, `cargo clippy --locked --all-targets -- -D
  warnings` and `cargo test --locked` pass there. (The current diff applies
  cleanly to `main` and passes the gates there; the lead checked this in a
  scratch clone.)

### D2 (P1) `--help` and `-h` as text must stay text, in the CLI and in MCP

- Change: show the per-command page only when `--help`/`-h` stands as an
  option of a CLI command: not after `--`, not as the value of an option,
  and never for an MCP tool call. Today the check in `run_inner` matches
  any argument equal to `--help` or `-h`, so `blt add -- --help` prints the
  add page instead of creating an issue titled `--help`, `blt note B1 -- -h`
  adds no note, `blt add y --body --help` prints the page, and MCP `add`
  with `{"title":"--help"}` returns the help page as a successful result
  and creates nothing. SPEC.md requires that a text value that looks like
  an option stays text, and MCP is out of scope for B18.
- Where: `src/commands.rs`, `run_inner` (the `tail.iter().any(...)` check);
  `tests/cli.rs`.
- Done when: `blt add -- --help` creates an issue titled `--help`;
  `blt note ID -- -h` adds the note `-h`; `blt add y --body --help` creates
  `y` with body `--help`; MCP `add` with title `--help` creates the issue;
  `blt add --help` and `blt add X -h` still print the page. Tests assert
  each of these, and the mutant "page shown whenever any argument equals
  `--help`/`-h`" is killed.

### D3 (P2) Self-describing, consistent placeholders on per-command pages

- Change: every option line uses the same self-describing placeholder as
  the command's synopsis. Today `note` has `--by NAME` in the synopsis and
  `--by BY` in Options; `add` has `--parent ID`/`--parent PARENT` and
  `--dep ID...`/`--dep DEP...`; `list` has `--markdown FILE`/`--markdown
  MARKDOWN`.
- Where: `src/commands.rs` `option_placeholder` / `option_label`;
  `tests/cli.rs` (command contract test).
- Done when: for every command, the placeholder of each option line equals
  the one in its synopsis, and a test asserts this for all `COMMANDS`. A
  test fails on any one-letter placeholder in a synopsis or option line,
  killing these mutants (both survive today): the `list` synopsis back to
  `--status S`; every option line rendered as `--opt N`.

### D4 (P2) No command or option ships without its own examples and description

- Change: remove the silent fallbacks (`_ => ["blt", "blt"]` in
  `command_examples`, `_ => arg.name.replace('_', " ")` in
  `option_description`) so that a command or option without its own
  entry fails the suite. Give every option a description that says what it
  does (today `update` shows `--title TITLE  title`, `--release RELEASE
  release`, `--number NUMBER  number`; `list` shows `--release RELEASE
  release`). Replace the `mcp` example `blt mcp --help`, which now only
  prints the page, with examples of running `mcp`.
- Where: `src/commands.rs` `command_examples`, `option_description`;
  `tests/cli.rs` `check_command_contract`.
- Done when: the test checks for every command that each example starts
  with `blt NAME`, that the page has a line for every CLI option in the
  command's `args`, and that no option description equals the option's own
  name. These mutants are killed (both survive today): the `update` arm of
  `command_examples` renamed so it falls back; the `priority` line dropped
  from every page.

### D5 (P2) The `approve` and `revise` pages describe subtasks (person's decision)

- Change: after D1, add one sentence to each page, matching SPEC.md after
  B20: `approve` also approves `proposed` subtasks; `revise` also returns
  `open` subtasks to `proposed` and refuses while any subtask is `claimed`
  or in `review`. This is now part of the B18 description.
- Where: `src/commands.rs` (`approve` and `revise` pages); `tests/cli.rs`
  (help page test).
- Done when: `blt help approve` and `blt help revise` show these sentences,
  and the help page test asserts both (removing either sentence fails it).

### D6 (P2) Describe the new behaviour in SPEC.md and README.md

- Change: SPEC.md states the per-command page (the three forms, stdout,
  exit 0, synopsis, options, examples), the usage hint on stderr with exit
  2, `blt help UNKNOWN` with exit 2, that the general help mentions
  `blt help CMD`, and the rule from D2; add matching items to the
  acceptance list. README.md mentions `blt help CMD` and `CMD --help`.
- Where: `SPEC.md:475-481` (Help text), `SPEC.md:595-596` (acceptance
  list), `README.md:220-221`.
- Done when: those statements are present, and each one is protected by a
  test named after it (TESTING.md).

### D7 (P3) `blt help CMD` with extra arguments is a usage error

- Change: `blt help update extra junk` today prints the page with exit 0;
  other commands refuse unexpected arguments.
- Where: `src/commands.rs` `run_inner`, the `"help"` arm.
- Done when: `blt help CMD EXTRA` exits 2 with a usage error, and a test
  asserts it.

### D8 (P3) Per-command pages fit 80 columns

- Change: wrap long synopsis lines on per-command pages like the general
  help does (today `blt help update` has a 104-column `Usage:` line,
  `add` 91, `list` 85).
- Where: `src/commands.rs` `command_help`.
- Done when: no line of any per-command page is longer than 80 columns,
  and the command contract test asserts this for all `COMMANDS`.

## Rejected points

| Point | Reason |
| --- | --- |
| Removal of the byte-for-byte check of the general help | Not a separate change: the contract does not require byte-for-byte output; the properties it does require are covered by D3, D4 and D6. |
| `blt help --json` reports `unknown command --json` | Consistent with `blt help UNKNOWN`; the contract asks for nothing else. |

## Decided by the person

- The `approve` and `revise` pages must describe how the command treats
  subtasks (from the B20 note on the issue). The person answered: yes;
  first rebase on `main`, then one sentence on each page matching SPEC.md,
  added to the B18 description, with an assertion in the help page test.
  This is D5; the lead updated the description with `blt update B18`.

## Sources

- `.blt/docs/79e69e/review/round-01/audit-lead.md` (lead-1 → D2, lead-2 →
  D3, lead-3 → D4, lead-4 → D6, lead-5 → D7, lead-6 → D1, lead-7 → D8).
- No other auditor reports existed in this round.
- `blt show B18` (description as updated in this round).
