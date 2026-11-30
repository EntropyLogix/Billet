# Audit: B30, round 01 (lead)

## Verdict

changes needed

The product code does what the contract asks, and every gate passes. Two
contract points have no test that can fail (lead-1, lead-2). The rest are
small points about tests, the text for agents, and the docs.

## Code state

`Code:` from crew: matches the handoff (HEAD 10982e9, diff b01f327f2048,
no untracked files). I audited the worktree `/config/workspace/Billet-b30`.
I ran probes and mutants in copies under the session scratch directory,
not in the worktree.

## Findings

### lead-1 (P2) No test can see a `parent` key in `show --json`

- Where: `src/commands.rs:2159` (`cmd_show` JSON); the handoff names
  `mcp_cli_parity_all_tools` (tests/cli.rs:3076) as the evidence.
- Problem: contract item 1 says there is no `parent` in JSON output. The
  parity test compares CLI with MCP, and both use the same code, so a
  `parent` key in both is equal. No test compares the whole `show` JSON
  object or its key set.
- Reproduce: in a copy, change the `show` format string to add
  `\"parent\":null,` after `\"priority\":{},`. `cargo test --locked`
  passes (mutant M9 survives). `blt show B1 --json` then prints
  `..."priority":2,"parent":null,"depends_on":[]...`.
- Expected: a case in an existing contract test compares the whole
  `show --json` object (or at least its full key list) with the contract
  in SPEC.md "Read JSON", so mutant M9 fails it.

### lead-2 (P2) No test proves that `approve` and `revise` change only the named issue

- Where: SPEC.md:187-192 ("Both change only the named issue"); tests
  `lifecycle_transition_matrix` (tests/cli.rs:4085) and
  `check_lifecycle_action`.
- Problem: contract item 1 says no approval rule acts on other issues.
  The handoff says the lifecycle test proves "change one file". The
  lifecycle registries have no other issue that is linked to the target, so
  a cascade over the one link that is left (`depends_on`) is not seen.
- Reproduce: in a copy, make `cmd_approve` also set every `proposed` issue
  whose `depends_on` holds the approved issue to `open` (mutant M7).
  `cargo test --locked` passes. Probe: `blt add a`, `blt add b --dep B1`,
  `blt approve B1` prints `approved B1`, and `blt list` shows `B2` as
  `open` with no history entry.
- Expected: a lifecycle case with a second linked issue (a dependent and a
  blocker in `proposed` and `open`). After `approve` and `revise` of the
  target, every other file in `.blt/` is byte for byte the same. Mutant M7,
  and the same cascade for `revise`, fail it.

### lead-3 (P3) The crew test cannot see `tree` in a role's output

- Where: `crew_has_no_subtask_rules` (tests/cli.rs:6922),
  `crew_review_loop` (tests/cli.rs:7005); `crew/bin/crew` `role_proposal`.
- Problem: the test looks for the text `blt tree` in `bin/crew`, but the
  script builds commands as `'%s tree %s' "$BLT" "$ID"`, so the literal is
  never in the file. `crew_review_loop` checks role output only for
  `subtask`.
- Reproduce: in a copy, add
  `printf '       %s tree %s\n' "$BLT" "$ID"` after the `Read:` line in
  `role_proposal` (mutant M15). `cargo test --locked` passes, and the
  architect and designer would tell agents to run a command that no
  longer exists.
- Expected: the check runs on what the roles print (the rendered
  commands), so a `blt tree` line in any role's output fails it.

### lead-4 (P3) The guard against `number: 0` in `validate` has no test

- Where: `src/issue.rs` `validate`, `if issue.number == 0`.
- Problem: changing the condition to `false` (mutant M4) leaves every test
  green. The CLI cannot reach it now (`decode` and the `Number` argument
  kind refuse 0), so only a level-1 case can protect it.
- Reproduce: mutant M4 in a copy; `cargo test --locked` passes.
- Expected: either a level-1 case in the codec tests shows that `encode`
  refuses an issue with number 0, or the guard is removed as unreachable.
  No dead check without a test.

### lead-5 (P3) Architect step 5 does not say what happens to the analysed issue

- Where: `crew/roles/architect.md` step 5 ("Large work").
- Problem: AGENTS.md asks for simple Basic English in text for agents. The
  step says "propose to the person a split into separate issues", with an
  unclear word order. It also does not say what the analysed issue itself
  becomes: one of the parts, or an issue that waits for the parts through
  `dep add`. Before, the parent-subtask link answered this; now an agent
  has to guess.
- Reproduce: read `crew/roles/architect.md` lines 25-30.
- Expected: one clear rule for the analysed issue, in plain words, and the
  same rule in `crew/README.md` (this needs the person's decision, see the
  decision).

### lead-6 (P3) The `blt start` blocker rule says the same thing twice

- Where: `src/instructions.rs:17`.
- Problem: "Work that must happen before your issue is a separate issue and
  a blocker ..." and later "If your issue needs other work first, add it as
  a blocker ..." give the same rule twice; "it" in the second sentence can
  point to the issue or the work. This text goes into every session, so
  each extra word costs every agent.
- Reproduce: `blt start`, the bullet about blockers.
- Expected: the rule is given once, with a clear object (for example "add
  that work as a blocker"); `start_covers_workflow_rules_in_order` and
  SPEC.md (Agent instructions list) follow the same text.

### lead-7 (P3) Grammar and line wrapping left after the edits

- Where: SPEC.md:142-143 ("`list`,\n  and `ready` warn": a comma before
  "and" with two items); SPEC.md:234 ("issue's own" as a short line);
  SPEC.md:514 ("returns the" as a short line); SPEC.md:484 (116
  characters); README.md:217 (127 characters).
- Problem: removing `tree` and `parent` left a comma and lines that were
  not wrapped again. Meaning is not changed.
- Reproduce: `awk 'length > 80' SPEC.md README.md` and read the lines
  above; compare with `git diff 10982e9 -- SPEC.md README.md`.
- Expected: "`list` and `ready` warn"; the changed paragraphs wrapped like
  the text around them.

## Verified claims

Gates (run by me in the worktree):

- `cargo fmt --check` → exit 0.
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0, no
  warnings.
- `cargo test --locked` → 11 unit + 74 integration tests pass, about 5.1 s
  on a built tree (handoff: 5.2 s and 5.4 s).

Probes with the branch binary (in a temporary registry):

- `blt update B1 --number 0` → usage error, exit 2.
- A file with `parent: null` and a dotted file `KEY.1.md` with
  `number: null`: `check` reports both as unreadable with the general hint
  "fix the file or restore it from version control", exit 1; `list` and
  `ready` skip each once with a warning and exit 0; `show KEY` and
  `claim KEY` refuse with `unknown frontmatter key "parent"`; `show KEY.1`
  is a usage error. This is the same behavior as a file with an unknown
  key `foo`, as contract item 2 asks. `add` after it gives `B3`, so the
  number of the unreadable file stays reserved.
- `blt mcp` `tools/list`: 23 tools, no `tree`; no tool description holds
  `subtask`, `parent`, `tree`, `ancestor`, or `descendant`.
- `blt --help` and `blt completion bash|zsh|fish|powershell`: no `tree`
  and no `parent`.
- `BLT_DIR=$PWD/.blt target/debug/blt check` in the worktree → `registry
  is clean`; the 32 changed `.blt` files lose exactly one line each,
  `parent: null`, and nothing else changes.
- `grep` of `src/` finds no `subtask`, `parent` field, `ancestor`,
  `descendant`, `deferred_by`, `root_key`, or `tree` command left; no
  comment was added in `src/`.
- TESTING.md names no subtask family or row (grep), so the handoff claim
  "no change needed" holds.
- SPEC.md, README.md, crew roles, crew README, templates: read in full in
  the diff; the only subtask words left are the new "no subtasks" rule and
  the old-format rule. Everything is in English.

Mutants (one copy of the worktree, each run with `cargo test --locked`):

| Mutant | Contract point | Result |
| --- | --- | --- |
| M1 `valid_key` accepts a dotted suffix | 1 no dotted keys | killed (`keys_references_and_handles`, `frontmatter_scalars_are_strict_and_name_the_field`, `format_kinds_accept_exactly_their_grammar`) |
| M2 `parse_reference` accepts `B12.3` | 1 no dotted handles | killed (`keys_references_and_handles`) |
| M3 `number: null` read as 1 | 1 number always positive; 2 no read tolerance | killed (`frontmatter_scalars_are_strict_and_name_the_field`) |
| M4 `validate` allows number 0 | 1 number always positive | survived → lead-4 |
| M5 readiness JSON keeps `deferred_by` | 1 no readiness JSON field | killed (`readiness_table`, `list_sort_by_creation_date`) |
| M6 readiness JSON keeps `subtasks` | 1 no readiness JSON field | killed (same two tests) |
| M7 `approve` opens proposed dependents | 1 no approval cascade | survived → lead-2 |
| M8 forced-claim history without `blockers` | 1 forced claim names only blockers | killed (`readiness_table`) |
| M9 `show` JSON keeps `parent: null` | 1 no `parent` in JSON | survived → lead-1 |
| M10 `claim --force` help names subtasks | 1, 3 help and MCP text | killed (`every_command_contract`) |
| M11 `add` accepts `--parent` (ignored) | 1 no `--parent` | killed (`every_command_contract`, `every_text_argument_by_kind`, `mcp_cli_parity_all_tools`) |
| M12 `decode` skips a `parent` line | 2 no read tolerance | killed (`frontmatter_scalars_are_strict_and_name_the_field`) |
| M13 `check` hint "remove the parent line" | 2 no conversion hint | killed (`damaged_registry_by_problem_kind`) |
| M14 `start` text names subtask `B12.3` | 3 `blt start` text | killed (`start_covers_workflow_rules_in_order`) |
| M15 crew proposal roles print `blt tree` | 3 crew | survived → lead-3 |
| M16 `tree` kept in `JSON_CMDS` | 1 no `tree` command | survived, equivalent: built and probed, `blt --json tree B1` and `blt tree B1 --json` still give `unknown command tree`, exit 2 |
| M17 Markdown snapshot keeps a `Parent:` fact | 1 no `parent` in output | killed (`list_markdown_writes_a_snapshot_outside_the_registry`) |
| M18 `encode` still writes `parent: null` | 2 on-disk format | killed (four codec tests) |

Points without their own mutant, and why:

- No `tree` command or MCP tool: the help family test reads `COMMANDS`
  and asserts that no help page and no top-level help holds `tree`
  (tests/cli.rs:6625-6631); adding the command back to `COMMANDS` would
  fail it. M16 shows the one other trace of `tree` has no effect.
- No check problems about descendants: the `MissingParent` and
  `UnresolvedReference` kinds are gone from `ProblemKind::ALL`, which
  `damaged_registry_by_problem_kind` iterates. A descendant problem cannot
  come back without a `parent` field, and M12 and M18 show the field cannot
  come back unseen.

## Not verified

- The integration step in the handoff: after `git rebase main`, the files
  that `main` added or changed since the branch (`1154ad`, `50581f`,
  `6433a1`, `781d99`) and any issue made meanwhile still carry
  `parent: null`. The main checkout now also has an untracked
  `.blt/open/91ed2a.md` (B33, made by another session at 10:18) with
  `parent: null`. Confirmed by: `grep -l '^parent:' .blt/open/*.md
  .blt/closed/*.md` empty and the new `blt check` clean on the rebased
  branch.
- macOS and the MSRV toolchain: I ran the suite only on Linux with the
  installed stable toolchain.
