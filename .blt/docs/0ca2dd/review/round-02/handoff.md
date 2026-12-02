# Handoff: B60, round 02

## Summary

Round 02 fixes D1 and D2 of the round-01 decision. Product code is unchanged since round 01.

## Changes

- tests/cli.rs `show_lists_the_issues_an_issue_blocks`: three waiting issues get numbers 100, 10 and 9 in reverse key order, so number order differs from key order and from string order. The test checks `Blocks: B9, B10, B100` and JSON/MCP `blocks` in that order.
- README.md: the `Blocks:` paragraph is wrapped like the text around it.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: test fails without number sort | In src/commands.rs I deleted the `waiting.sort_by(...)` line, then ran `cargo test --test cli show_lists_the_issues -q` 5 times: 5 FAILED. |
| D1: test fails when sorting by key | I changed the sort to `a.id.cmp(&b.id)`, then ran the same command 5 times: 5 FAILED. |
| D1: real code passes | Same command with real code, 5 runs: 5 ok. Assertions: tests/cli.rs `show_lists_the_issues_an_issue_blocks` (`lines`, `["blocks"]` for CLI and MCP). |
| D2: wrapped | `awk 'length>80{print FNR}' README.md` lists no line from 440 to 450. |
| Contract: Blocks line, JSON, MCP, no file change, empty case | Same test: `Blocks:` before `Ready:`, `blocks` JSON, MCP `show`, `tree_bytes` equal after `show`, no `Blocks:` and `[]` for an issue with no waiters; closed waiter still listed. |
| Gates | `cargo fmt`; `cargo clippy -q --all-targets -- -D warnings` exit 0; `cargo test -q`: all ok (163 passed in tests/cli.rs). |

## Checks run

- The three commands above. Source files were restored after each mutation; `git status` shows only README.md, SPEC.md, src/commands.rs, tests/cli.rs.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b60
Branch: b60-show-the-issues-an-issue-blocks-in-blt-show
Fingerprint: HEAD 64ce6e1d6ba0a909ceb9c12464dda755d3582d9d diff 3353ccaa8a51 untracked e69de29bb2d1
Change: 0af73c927b0eb3d700611e34ced6880eda3b977f
