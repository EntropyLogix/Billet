# Audit: B32, round 04 (lead)

## Verdict

accepted

## Code state

`blt-crew audit B32` and `blt-crew status B32` (before and after the audit): "matches the handoff (HEAD 71e2bda4534fe533e1ea5922847b4671a6e7c699 diff 8aff1a474ed5 untracked e69de29bb2d1)". Worktree `/config/workspace/Billet`, branch `main`.

## Findings

None.

## Verified claims

- Round 03 D1.1 (text names the linked worktree): read `src/store.rs:326-330`: "main checkout {} does not list linked worktree {}; run `git worktree repair` in this linked worktree; {never}". The assertion is at `tests/cli.rs:545`.
- Round 03 D1.2 (following the hint repairs the state): read `tests/cli.rs:552-563`. The test runs `git worktree repair` in `wt-moved`, then gets "partial .blt registry" (the main `.blt` is the empty directory made at `tests/cli.rs:538`; the branch copy is complete from the commit, so the error comes from the main registry), runs `blt init --no-hooks` in main, then `blt ready` in `wt-moved` exits 0 and `blt check` names `<main>/.blt`. The handoff explains the setup difference, as the decision asked.
- Own probe (Git 2.43.0, in a temporary directory under `tmp/`, removed): a moved linked worktree, blt run from a subdirectory `wt-moved/sub`. `blt ready` gives the new hint, exit 1. `git worktree repair` run in that subdirectory prints "repair: gitdir incorrect: …", exit 0. Then `blt ready` exits 0. So the hint works also from a subdirectory of the linked worktree.
- Round 03 D2 (handoff): the handoff lists all four gates with results and the fingerprint; crew says it matches.
- Gates, run by me in `/config/workspace/Billet`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0 (lib 11, cli 74 passed); `cargo +1.89 test --locked` exit 0 (lib 11, cli 74 passed).
- Mutants, each run with `cargo test --locked --lib --test cli` in a copy of the tree under `tmp/` (removed after). All were killed (exit 101):

| Mutant | Contract point | Killed by |
| --- | --- | --- |
| M1 "repair` in this linked worktree;" -> "repair` in the main checkout;" | item 2 (repair hint) | `linked_worktree_refusals_do_not_use_branch_registry` |
| M2 "repair` in this linked worktree;" -> "repair`;" | item 2 | same |
| M3 "repair` in this linked worktree;" -> "repair` there;" (the old text) | item 2 | same |
| M4 main checkout path moved out of its place in the Unlisted text | item 2 | same |
| M5 workflow: drop `--approved` from the person-asked add command | item 3 | `start_covers_workflow_rules_in_order` |
| M6 workflow: drop the `blt note` for found work | item 3 | `start_covers_workflow_rules_in_order` |
| M7 MCP `add`: no special description (condition never true) | item 3 | `mcp_tools_list_dispatcher_consistency` |
| M8 MCP `add`: drop the "stays a proposal, with a `note`" clause | item 3 | `mcp_tools_list_dispatcher_consistency` |
| M9 `blt add` help details not shown | item 3 | `every_command_contract` |
| M10 `--approved` option text changed to "create the issue as proposed" | item 3 | `every_command_contract` |
| M11 AGENTS.md line changed | item 6 | `agent_instruction_line_states_preserve_outside_bytes`, `init_installs_agent_integrations_idempotently`, `init_keeps_antigravity_on_agents_without_a_hook` |

- Round 02 and round 03 decisions: the round 03 lead checked round 02 D1-D4 as done; the round 04 diff of `src/` changes only `src/store.rs:327` against round 03 (handoff claim), and the rest of the diff reads the same as audited in round 03 (`git diff src/ crew/ README.md`).

## Not verified

- Texts that have no test (the person decided in round 02 not to ask for tests for them) were not checked again by mutants in this round; round 03 read them.
