# Handoff: B32, round 03

## Summary

Round 03 makes the fixes from `.blt/docs/781d99/review/round-02/decision.md` (D1-D4). The repair hint names the main checkout again, five texts get back their old meaning in Basic English, and two agent texts now have tests. The work stays on `main`; B34's files (`.blt/open/6433a1.md`, `.blt/docs/6433a1/`) were not touched.

## Changes

- D1: `src/store.rs:327` now says "run `git worktree repair` in the main checkout". `linked_worktree_refusals_do_not_use_branch_registry` checks that whole part of the text (`tests/cli.rs:545`).
- D2.1: `src/store.rs:773`: "cannot recover pending .blt/.move: {e}; recovery needs a writable registry; inspect it with `blt check`".
- D2.2: `src/store.rs:783`: ".blt/.move is pending but has no lock; inspect it with `blt check`, then run a write command where .blt is writable".
- D2.3: `src/commands.rs:1075`: `claim` description is "start work on an open issue".
- D2.4: `src/commands.rs:1315-1316`: `claim --by` is "assignee: your role or session name"; `note --by` is "author: your role or session name".
- D2.5: `src/instructions.rs:26`: "Each tool does the same as the `blt` command with its name." `mcp_initialize_protocol` is updated (`tests/cli.rs:2759`).
- D3.1: `command_contract_globals` (run by `every_command_contract`) compares the whole `blt help list` page exactly (`tests/cli.rs:6727-6746`).
- D3.2: `start_covers_workflow_rules_in_order` has the whole "- If you stop" bullet in its passage list (`tests/cli.rs:2627-2629`, asserted at `tests/cli.rs:2635`).
- D4: this handoff.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:545` asserts "run `git worktree repair` in the main checkout;". Mutant MD1 (`repair` in the main checkout;` -> `repair`;` in `src/store.rs`): `cargo test --locked --lib --test cli` exit 101, fails `linked_worktree_refusals_do_not_use_branch_registry`. |
| D2.1 | `src/store.rs:773` (read in the code). No test, as the decision says (lead-4). |
| D2.2 | `src/store.rs:783` (read in the code). No test, as the decision says (lead-4). |
| D2.3 | `blt help claim` prints "start work on an open issue"; `blt --help` line 23: `claim ID [--by NAME] [--force]  start work on an open issue`. `every_command_contract` passes (layout and 80 columns). |
| D2.4 | `blt help claim` prints `--by NAME   assignee: your role or session name` (run by me). `note --by` text read in `src/commands.rs:1316`. |
| D2.5 | `mcp_initialize_protocol` compares the full instructions text, `tests/cli.rs:2759`; passes. |
| D3.1 | `tests/cli.rs:6727-6746` compares `blt help list` exactly. Mutant MS ("Each row shows ID, status, priority (P0-P4), assignee, and title." -> "Each row shows the title." in `src/commands.rs`): exit 101, fails `every_command_contract`. |
| D3.2 | `tests/cli.rs:2627-2629`, asserted at `tests/cli.rs:2635`. Mutant MB ("If you stop, leave a `blt note`. Run" -> "If you stop, run" in `src/instructions.rs`): exit 101, fails `start_covers_workflow_rules_in_order`. |
| D4 | This file; fingerprint below is from `blt-crew fingerprint` after the last edit and check. |

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo test --locked --lib --test cli`: exit 0 (lib 11 passed, cli 74 passed).
- `cargo +1.89 test --locked`: exit 0 (lib 11 passed, cli 74 passed, other targets 0 tests).
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- Mutants MD1, MS, MB: each applied alone, `cargo test --locked --lib --test cli` exit 101 with the test named above, then the file was restored (checked with `grep -c`, each original text found once).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet
Branch: main
Fingerprint: HEAD 65e5ef0b5265d66c3fa69c2b6ed1c9856d7dab0c diff 2a40f5732b2d untracked e69de29bb2d1
