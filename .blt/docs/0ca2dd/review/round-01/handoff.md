# Handoff: B60, round 01

## Summary

`blt show ID` prints a `Blocks:` line and JSON `show` has a `blocks` list: the issues whose `depends_on` has ID. It is computed on each run and stored nowhere.

## Changes

- `src/commands.rs` `cmd_show`: collect usable issues whose `depends_on` has ID, any status, sorted by number. Text: `Blocks: B2, B3` just before `Ready:` (no line when empty). JSON: `blocks` before `readiness` (`[]` when empty). The MCP `show` tool runs the same command.
- `SPEC.md` (Issue Workflow, Read JSON) and `README.md` (Dependencies): documented.
- `tests/cli.rs`: new test `show_lists_the_issues_an_issue_blocks`; the exact JSON in `numbers_follow_the_configured_prefix` now has `"blocks":[]`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `blt show` lists the waiting issues | `tests/cli.rs` `show_lists_the_issues_an_issue_blocks`: `Blocks: {b}, {c}` line; order `Blocks:` then `Ready:` then `Documents:` is asserted |
| `blt show --json` has `blocks` | same test: `show_value(d, &a)["blocks"] == [b, c]`; `[]` for an issue that blocks none; `numbers_follow_the_configured_prefix` shows `"blocks":[]` |
| Any status | same test: `c` closed, `blocks` of `a` still `[b, c]`; `z` closed is listed in `blocks` of `c` |
| No line when empty | same test: `!show(z).contains("Blocks:")` |
| MCP gives the same data | same test: `mcp_call "show"` gives `blocks == [b, c]` |
| No issue file changes | same test: `tree_bytes(.blt)` equal before and after `show`; issue file has no `blocks` text |
| SPEC.md and README.md updated | `git diff SPEC.md README.md` (not verified by a test) |

## Checks run

- `cargo fmt --check`: ok.
- `cargo clippy --all-targets -- -D warnings`: no output, ok.
- `cargo test -q`: 163 passed in `tests/cli.rs`, 11 in the other test target; 0 failed.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b60
Branch: b60-show-the-issues-an-issue-blocks-in-blt-show
Fingerprint: HEAD 64ce6e1d6ba0a909ceb9c12464dda755d3582d9d diff 69e9c06ea6c6 untracked e69de29bb2d1
