# Decision: B32, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Say where to run `git worktree repair`

- Change: the `Linked::Unlisted` text in `unusable_worktree` says, in Basic English, that `git worktree repair` runs in the main checkout (for example "main checkout {} does not list linked worktree {}; run `git worktree repair` in the main checkout; {never}"). The old text said "run `git worktree repair` there", where "there" was the main checkout; round 02 lost that place.
- Where: `src/store.rs:327`; the test `linked_worktree_refusals_do_not_use_branch_registry` in `tests/cli.rs`.
- Done when: the error names the main checkout as the place to run the command; a test checks that part of the text, so that a mutant that drops "in the main checkout" (or the equal words you choose) fails `cargo test --locked --lib --test cli`.

### D2 (P3) Put back small lost meanings

- Change: keep Basic English, but give back the old meaning in each of these texts:
  1. `src/store.rs:773` (`with_read`, recovery failed): say that recovery needs a writable registry, and keep "`blt check`". Old text: "pending .blt/.move recovery failed: {e}; finishing the journal needs a writable registry — inspect it with `blt check`".
  2. `src/store.rs:783` (pending move, no lock): say to run a write command where .blt is writable, not only "write". Old text: "... inspect with `blt check` and run a write command where .blt is writable".
  3. `src/commands.rs:1075` (`claim` description): say the issue is open (for example "start work on an open issue"). Only open issues can be claimed: `blt claim` on a proposed or a claimed issue exits 1.
  4. `src/commands.rs:1316-1317` (`claim --by`, `note --by`): say what the name is for: the assignee for `claim`, the author for `note` (for example "assignee: your role or session name").
  5. `src/instructions.rs:26` (MCP instructions): say that each tool does the same as the `blt` command with that name, not only that the names match. Old text: "Each tool mirrors the command of the same name."
- Where: the files and lines above.
- Done when: each text has the old meaning in Basic English; the general help still fits the `every_command_contract` layout; tests that compare these texts (`mcp_initialize_protocol` for item 5) are updated and pass. No new tests are needed for items 1-4 (see Rejected points, lead-4).

### D3 (P3) Protect two agent texts with tests

- Change: add test checks for two texts that no test reads now:
  1. the new `list` details line "Each row shows ID, status, priority (P0-P4), assignee, and title." (`src/commands.rs:1386`): compare the `blt help list` page, or at least this line, exactly;
  2. the workflow bullet "- If you stop, leave a `blt note`. Run `blt unclaim ID` if you will not continue." (`src/instructions.rs:18`): add it to the whole-passage list in `start_covers_workflow_rules_in_order`.
- Where: `tests/cli.rs` (`every_command_contract` or a new test for item 1; `start_covers_workflow_rules_in_order` near `tests/cli.rs:2598-2629` for item 2).
- Done when: these mutants fail `cargo test --locked --lib --test cli`:
  - MS: "Each row shows ID, status, priority (P0-P4), assignee, and title." -> "Each row shows the title.";
  - MB: "If you stop, leave a `blt note`. Run" -> "If you stop, run".

### D4 (P3) Handoff for round 03

- Change: write the round 03 handoff in English through `blt-crew dev B32`, with all four README gates and their results, and the mutants you ran for D1 and D3.
- Where: `.blt/docs/781d99/review/round-03/handoff.md`.
- Done when: the handoff lists `cargo fmt --all -- --check`, `cargo test --locked --lib --test cli`, `cargo +1.89 test --locked`, `cargo clippy --locked --all-targets -- -D warnings` with results, and its fingerprint matches.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-4 (no tests for `claim` description, `claim --force` option, duplicate key error, the two pending-move errors, the AGENTS.md metadata hint) | The person decided not to ask for these tests in B32: no test read these texts at HEAD either, and contract item 5 asks only to update tests that compare them. Do not add tests for them only for this reason. (D2 still changes the words of some of them.) |
| D7 of round 01, no test for the handoff template Fingerprint line | Round 01 did not ask for one; mutant MAB survives by design. Do not add a test. |
| `Code:` CHANGED warning | HEAD moved only by commit `65e5ef0`, which changes `.blt/open/1154ad.md` (another issue); the B32 diff hash is the same. Nothing to do. |

## Decided by the person

- lead-4: do not require new tests in B32 for texts that had no test before ("Nie wymagać").
- From round 01, still in force: keep the old AGENTS.md line; keep the work on `main` for this issue. Do not touch B34's files in the same tree (`.blt/open/6433a1.md`, `.blt/docs/6433a1/`).

## Sources

- `.blt/docs/781d99/review/round-02/audit-lead.md` (lead-1 … lead-4). No other auditor reports were present when the lead decided (`blt-crew status B32` listed only the lead's report).
- `blt show B32` (contract), `.blt/docs/781d99/review/round-02/handoff.md`, `.blt/docs/781d99/review/round-01/decision.md` (all D1-D9 checked as done).
