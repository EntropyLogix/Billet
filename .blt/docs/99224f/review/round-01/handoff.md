# Handoff: B74, round 01

## Summary

Reviewed the text for agents in the order of the contract: conflicts, rules said twice, sentences with more than one meaning, length. Text only; behavior did not change. The full list, with file, line, choice and sizes, is in `.blt/docs/99224f/review.md`.

## Changes

- `src/instructions.rs`: the blocker sentence of the workflow has one meaning; the MCP refusal sentence is shorter.
- `loop/SKILL.md`: one place for the rules that every role needs: refusal, order of rules, language and "keep as printed" (they were in up to six role files). The archivist exception is shorter; its rights are in `archivist.md`.
- `loop/roles/*.md`: conflicts C1, C2, C4 fixed and rules R1-R16 kept in one place (see `review.md`); five sentences with more than one meaning rewritten; words that change nothing removed.
- `src/check.rs`: the two `blt check` hints that told the reader to run `blt dep rm` now say a person does it (C3).
- `tests/cli.rs`: tests that check these texts changed with them.
- `loop/templates/*.md`, `loop/bin/loop`: no change.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Conflicts: order 1 | `review.md` "Conflicts" C1-C4. C3: `tests/cli.rs:5682`, `tests/cli.rs:5698` assert the new `blt check` hints. C1: `git diff 2c0769c -- loop/roles/auditing.md`. |
| Rules said twice: order 2 | `review.md` "Rules said twice" R1-R16 and "Kept on purpose". New SKILL rule checked at `tests/cli.rs:15454`. |
| More than one meaning: order 3 | `review.md` "More than one meaning". `tests/cli.rs:13082` (contract audit P1 rule), `tests/cli.rs:8427` (lead verdicts), `start_covers_workflow_rules_in_order` (`tests/cli.rs:2870`, workflow blocker sentence), `mcp_initialize_protocol` (`tests/cli.rs:3077`, MCP text). |
| Length: order 4 | `review.md` "Length" and "Size in bytes"; roles and SKILL.md 39131 -> 36453 bytes (`cat loop/SKILL.md loop/roles/*.md \| wc -c`, before from `git show 2c0769c:...`). |
| Behavior does not change | `git diff 2c0769c --stat -- src loop/bin`: only text in `src/instructions.rs` and `src/check.rs` strings; `loop/bin/loop` unchanged. |
| When a test checks a text, change it with it | `tests/cli.rs` changed at the lines above and at `tests/cli.rs:7940` (architect large work), dev first-role block near `tests/cli.rs:8725`, lead accepted sentence near `tests/cli.rs:8403`. |
| `review.md` lists each conflict and rule said twice with file, line and choice | `.blt/docs/99224f/review.md` "Conflicts" and "Rules said twice". |
| `review.md` gives the size of each file before and after | `.blt/docs/99224f/review.md` "Size in bytes" (`wc -c` before at `2c0769c` and after). |
| Gates pass | see Checks run. |
| Help and messages in `src/*.rs` and `loop/bin/loop` | Read `blt help` and `blt help CMD` for every command, `blt-loop` usage, the `Next:` lines of `loop/bin/loop`, and the hints in `src/*.rs` that name a command. Only C3 found. Not verified: the 166 refusal messages of `loop/bin/loop` and the other Rust error messages were not read one by one for length (order 4). |

## Contract notes

No `Contract notes:` line in the header.

## Checks run

- `cargo fmt --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked`: exit 0, 197 + 11 passed, 0 failed
- `cargo package --locked --allow-dirty`: exit 0 (`--allow-dirty` because the work is not committed)

## Disputed

- Moving the rules for every role into `SKILL.md` assumes that `SKILL.md` is in every role's context. It is: a person starts a role with `/blt-loop`, `$blt-loop` and so on, and `session start` starts it with the same command (`call=/blt-loop ...` in `loop/bin/loop:3497`). An agent that runs `bin/loop` without the skill would not see these rules. An auditor may want them back in the role files.

## Unrelated problems recorded

- `loop/README.md` (printed by `blt-loop flow`, so agents read it) is not in the file list of the contract and was not reviewed. Recorded as proposal B75.

Worktree: /config/workspace/Billet-b74
Branch: b74-review-the-text-for-agents-before-the-release
Fingerprint: HEAD 2c0769c310c12f49976f52b47e1626c136b150f6 diff 8dbcc1ef62a0 untracked e69de29bb2d1
