# Audit: B32, round 02 (lead)

## Verdict

changes needed: lead-1 (P2), lead-2 (P3), lead-3 (P3); lead-4 (P3) goes to the person. All D1-D9 items of round 01 are done.

## Code state

`Code:` line from crew: CHANGED since the handoff. HEAD moved from `fa1f28d` to `65e5ef0`; the diff and untracked hashes are the same. `git show --stat 65e5ef0` changes only `.blt/open/1154ad.md` (another issue). So the B32 code is the code of the handoff. I audited the working tree on `main` as it is now.

## Findings

### lead-1 (P2) Worktree repair hint no longer says where to run it

- Where: `src/store.rs:327` (`Linked::Unlisted` in `unusable_worktree`).
- Problem: the old text was "the main checkout {} does not list this linked worktree {}; run `git worktree repair` there; ...". "there" is the main checkout. The new text is "main checkout {} does not list linked worktree {}; run `git worktree repair`; ...". It does not say where to run the command, so an agent runs it in the linked worktree where it got the error. This changes the meaning, against contract item 2. The test `linked_worktree_refusals_do_not_use_branch_registry` checks only that "git worktree repair" is in the text (mutant MO killed), not the place.
- Reproduce: `git diff -- src/store.rs`, hunk `@@ -316,24 +316,20 @@` (read in the diff).
- Expected: the hint says, in Basic English, to run `git worktree repair` in the main checkout (for example "run `git worktree repair` in the main checkout"), and a test compares that part of the text.

### lead-2 (P3) Small meaning losses in other rewritten texts

- Where and problem (each read in `git diff`; the claim status checked by a probe):
  1. `src/store.rs:773` (`with_read`): "pending .blt/.move recovery failed: {e}; finishing the journal needs a writable registry — inspect it with `blt check`" became "cannot recover pending .blt/.move: {e}; use `blt check`". The cause "it needs a writable registry" is gone.
  2. `src/store.rs:783`: "... run a write command where .blt is writable" became "... then write where .blt is writable". "write" alone does not say "run a `blt` command that writes".
  3. `src/commands.rs:1075`: `claim` "start work on an open issue" became "start work on an issue". Probe: `blt claim` on a proposed issue -> "issue B1 awaits approval; is not ready: status proposed", exit 1; on a claimed issue -> "is not ready: status claimed", exit 1. Only open issues can be claimed, so "open" is part of the meaning.
  4. `src/commands.rs:1316-1317`: `claim --by` lost "assignee:" and `note --by` lost "author:". Both now read "your role or session name"; the option no longer says what the name is used for.
  5. `src/instructions.rs:26` (MCP instructions): "Each tool mirrors the command of the same name" became "Each tool has the same name as its command". "mirrors" said the tool does what the command does; the new text says only that the names match (and `dep_add` / `dep_rm` do not have the name of a command).
- Reproduce: `git diff -- src/store.rs src/commands.rs src/instructions.rs`; probe above for item 3.
- Expected: each text keeps the old meaning in Basic English: (1) says that recovery needs a writable registry; (2) says to run a write command where .blt is writable; (3) says the issue is open; (4) says the name is the assignee / the author; (5) says each tool does the same as the `blt` command with that name. Tests that compare these texts are updated.

### lead-3 (P3) Two agent texts have no test that protects them

- Where: `src/commands.rs:1386` (new `list` details line); `src/instructions.rs:18` (the "If you stop" workflow bullet).
- Problem: mutants in a copy of the repository, run with `cargo test --locked --lib --test cli`:
  - MS: "Each row shows ID, status, priority (P0-P4), assignee, and title." -> "Each row shows the title.": SURVIVED. This text is new in round 02 (D8 moved the column list here from the general help) and no test reads it.
  - MB: "If you stop, leave a `blt note`. Run" -> "If you stop, run": SURVIVED. The workflow block is the main text of this issue; D5 asked for whole-sentence checks of "at least" some bullets, and this rule (leave a note when you stop) is not protected by any token or sentence.
- Reproduce: apply each mutant in a copy, run the tests: exit 0.
- Expected: a test compares the `blt help list` page (or at least the details line) exactly, and `start_covers_workflow_rules_in_order` compares the whole "- If you stop" bullet. Both mutants are killed.

### lead-4 (P3) Rewritten texts that no test reads (were untested before too)

- Where: `src/commands.rs:1075` (`claim` description), `src/commands.rs:1318` (`claim --force` option), `src/integration.rs:146` (duplicate key), `src/store.rs:773` and `:783` (pending move), `src/instructions.rs:66` (AGENTS.md hint).
- Problem: mutants MU ("start work on an issue" -> "finish work on an issue"), MH ("ignore unfinished blockers" -> "ignore all checks"), MN ("blt will not edit this file" -> "blt will edit this file"), MP (drop "; use `blt check`"), MQ (hint -> "delete .blt/.move"), MR (AGENTS.md metadata hint -> "run blt init") all SURVIVED. At HEAD no test read the old texts either (`git show HEAD:tests/cli.rs | grep -cF` for each old text -> 0). Contract item 5 asks to update tests that compare these texts; it does not ask for new tests.
- Reproduce: apply each mutant in a copy, run `cargo test --locked --lib --test cli`: exit 0.
- Expected: for the person: new tests for these texts in B32, or not (they were untested before).

## Verified claims

- Gates (run by me in the shared tree): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --lib --test cli` lib 11 passed, cli 74 passed; `cargo +1.89 test --locked` lib 11, cli 74, exit 0.
- D1: `git diff e9d6b8a -- src/instructions.rs | grep -c '^[-+]const LINE'` -> 0. README diff has one hunk `@@ -65,9 +65,12 @@`; README.md:497 has the old line. `target/debug/blt check` here -> "registry is clean", exit 0. Probe: new git repo, `blt init --no-hooks` with installed `blt 1.1.0`, then `target/debug/blt init --no-hooks` -> ".blt/ already initialized"; `sha256sum AGENTS.md` c48a1f78…c917e before and after. Mutant M-line (drop "before you begin") killed by `agent_instruction_line_states_preserve_outside_bytes`, `init_installs_agent_integrations_idempotently`, `init_keeps_antigravity_on_agents_without_a_hook`.
- D2: `blt help add` prints the option "create the issue as open, not proposed" and the details block (output read). `every_command_contract` compares the whole page (`tests/cli.rs:6700-6719`, read). Mutants M2, MI ("create the issue as proposed"), MZ (details "stays a proposal" -> "is approved") killed.
- D3: `tools/list` over `blt mcp` (probe) returns the `add` description as in the handoff; the input field is `approved` and the tool `note` exists. Test at `tests/cli.rs:2814-2817` (read). Mutant MX ("stays a proposal" -> "is approved") killed.
- D4: `target/debug/blt start` output read; all five meanings are there. MCP `initialize` instructions carry the same block.
- D5: `tests/cli.rs:2598-2629` compares seven whole passages with `assert_eq!` (read). Mutants M1b, M1c, M4, M5, M6 (handoff text) killed by `start_covers_workflow_rules_in_order`. Extra mutants killed: MA (scope sentence), MC (NAME sentence), MD (personal preferences), MF (install), MG (`blt ready` sentence), MV (decisions without "return for rework"). MB survived: lead-3.
- D6: README.md:68-73 read, no "you". Fragment in `tests/cli.rs:2541`. Mutant MY ("stays a proposal" -> "is added with `--approved`") killed.
- D7: `crew/templates/handoff.md:18` read; says "as the last step". Mutant MAB ("first, run") survived; D7 did not ask for a test. No heading changed (`git diff -- crew/` one line).
- D8: texts read in the diff; `grep -rnE 'manually|refusing|e\.g\.|i\.e\.' src/` finds nothing. Mutants killed: MJ (`.blt/.move` hint), MK (memory.md hint), ML (cycle hint), MM ("will not nest"), MO (drop `git worktree repair`), MT (number hint "a person" -> "an agent"). MS survived: lead-3.
- D9: handoff in English, lists the four gates.
- Contract item 3 default: mutant MW (`add` always approved) killed by `lifecycle_transition_matrix` and three other tests.
- MCP instructions: mutant ME (refusal -> "retry it in a shell") and MAA (drop "same name" sentence) killed by `mcp_initialize_protocol`.
- Contract item 4: `grep` of README.md, SPEC.md, TESTING.md for the old texts finds only SPEC.md:331, 368, 467-468, which describe the rules in their own words with the same meaning; no change needed.
- Mutants ran in a copy under `tmp/` (one at a time, file restored after each); the copy is deleted, and `git diff --stat` of the shared tree is the same as before.

## Not verified

- I did not run the error paths of lead-2 items 1-2 (they need a pending `.blt/.move` with a lock and a read-only registry); the text was read in the code only.
- Whether `git worktree repair` really must run in the main checkout for the `Unlisted` case (lead-1) I took from the old text, not from a Git probe. A probe with a main checkout whose `.git/worktrees/<name>` was removed would confirm it.
