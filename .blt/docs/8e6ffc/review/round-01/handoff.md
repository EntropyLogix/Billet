# Handoff: B52, round 01

## Summary

New fixed `AGENTS.md` line: "if the `blt` workflow is not already in your context, run `blt start`". `blt check` accepts the new and the old line. `blt init` replaces the old line in place. README and SPEC now say the hook output includes project memory. Work is not committed.

## Changes

- `src/instructions.rs`: `LINE` is the new text; `OLD_LINE` keeps the old text. `present` (used by `check`) accepts either. `update` (used by `init`) returns `None` when the new line is present; else replaces every old line with the new line and keeps each line ending (`\n`, `\r\n`, or none); else appends as before.
- `AGENTS.md` (this repository): old line replaced with the new line.
- `README.md`: new line text; the line is the same with and without hooks; the old line still passes `check` and `init` replaces it; hook payload = workflow + project memory from `.blt/memory.md`, no issue contents.
- `SPEC.md`: same points in "Agent Instructions Line" and in the `blt init` hook paragraph; the old line is quoted.
- `tests/cli.rs`: `AGENTS_LINE` is the new line; new `OLD_AGENTS_LINE`; new old-line and both-lines cases in `agent_instruction_line_states_preserve_outside_bytes`; new test `docs_state_agents_line_and_hook_memory`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. New fixed line, same with and without hooks | `src/instructions.rs:27` is the only line constant `init` writes; `init` has no hook branch for it (`src/integration.rs:18`). tests/cli.rs:2525-2530: `init --no-hooks` writes `{AGENTS_LINE}\n`; tests/cli.rs (`init_keeps_antigravity_on_agents_without_a_hook`): `init` with hooks writes the same `{AGENTS_LINE}\n` |
| 2. `check` accepts the new line and the old line | tests/cli.rs:2596 (`ag-cur*`, new line) and tests/cli.rs:2614 (`ag-old*`, old line): `check` exit 0, "clean", files unchanged; tests/cli.rs:2627 (`ag-both*`): clean |
| 3. `init` replaces the old line, no other bytes change; new-line file stays byte-for-byte | tests/cli.rs:2614: for LF and CRLF, old line alone, between other text, at end without newline, and twice → exact expected bytes with only the line replaced; `check` clean after. tests/cli.rs:2596 and :2627: file with the new line (also with the old line next to it) is byte-for-byte unchanged after `init` |
| 4. README and SPEC match the code on hook memory | Code: `cmd_start` hook branch calls `start_memory` (`src/commands.rs:1749`). tests/cli.rs:2011-2024: hook `additionalContext` equals `start --json` workflow and contains the remembered fact. tests/cli.rs:2635: README and SPEC state "the workflow and the project memory" and no longer contain "memory contents" |
| 5. README, SPEC, `AGENTS.md`, tests updated | tests/cli.rs:2635: `AGENTS.md` has the new line; README and SPEC contain it; SPEC contains the old line. `git diff --stat`: AGENTS.md, README.md, SPEC.md, src/instructions.rs, tests/cli.rs |
| Rule: Basic English for agent text | New line and doc text read by hand; not verified by a test |
| Gates | See "Checks run" |

## Checks run

In `/config/workspace/Billet-b52`:

- `cargo fmt --check` → exit 0
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0
- `cargo test -q` → exit 0; 11 + 159 tests passed, 0 failed
- `cargo +1.89 test --locked -q` → exit 0; 11 + 159 tests passed, 0 failed

## Disputed

- Workflow: AGENTS.md says to work in a linked worktree `../Billet-b52`; blt-loop recorded the main checkout. AGENTS.md has priority, so the work is in `/config/workspace/Billet-b52` on branch `b52`.
- The developer rule says to ask about the designer for a visible change. The person chose the exact line text in this session before the issue was made, so I did not ask.

## Unrelated problems recorded

- B53 (proposed): the workflow text itself starts with "Run `blt start`.", so the hook payload can still lead an agent to run `blt start` again. Note on B52.

Worktree: /config/workspace/Billet-b52
Branch: b52
Fingerprint: HEAD 83699957c133fa3239afbcf8cec260e6ed0476ff diff 337cfc4802ba untracked e69de29bb2d1
