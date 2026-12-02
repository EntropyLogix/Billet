# Audit: B60, round 02 (lead)

## Verdict

accepted: D1 and D2 of round 01 are done; gates pass; no findings.

## Code state

`Code:` from blt-loop: matches the handoff (HEAD 64ce6e1, diff 3353ccaa8a51, untracked e69de29bb2d1). Read as `git diff 64ce6e1` in /config/workspace/Billet-b60: README.md, SPEC.md, src/commands.rs, tests/cli.rs. Product code (src/commands.rs) is the same as in round 01, as the handoff says.

## Findings

None.

## Verified claims

Gates (commands run in /config/workspace/Billet-b60):
- `cargo fmt --check`: exit 0.
- `cargo clippy -q --all-targets -- -D warnings`: no output, exit 0.
- `cargo test -q`: 11 + 163 passed, 0 failed, exit 0.

Previous decision:
- D1: tests/cli.rs `show_lists_the_issues_an_issue_blocks` sorts the three waiting issues by key and gives them numbers 100, 10, 9, so key order is the reverse of number order and string order (`B10, B100, B9`) also differs. It checks the `Blocks:` line, CLI JSON `blocks` and MCP `blocks` against `B9, B10, B100`. Mutants below: each fails in 5 of 5 runs; real code passes 5 of 5. Done.
- D2: `awk 'length>80{print FNR}' README.md` lists no line from 438 to 452; README.md:443-448 is wrapped near 78 characters; text is the same as in round 01 plus the wrap. Done.

Contract points (test assertions read in tests/cli.rs, code read in src/commands.rs:2235-2295):
- `blt show` lists waiting issues: `Blocks:` line before `Ready:` (assertion on `at("Blocks:") < at("Ready:")`).
- `blt show --json` has `blocks`; `numbers_follow_the_configured_prefix` has `"blocks":[]`.
- Any status: closed waiter `B10` still listed; closed `z` listed for `B10`.
- Empty case: no `Blocks:` line and `[]` for `z`.
- MCP: `show` through `McpSession` gives the same list.
- No issue file changes: `tree_bytes(.blt)` equal before and after `show`; issue file has no `blocks`.
- SPEC.md and README.md: diff read; text matches the code.

Mutants (copy of the worktree in tmp/, deleted after; each run is `cargo test -q --test cli show_lists_the_issues` 5 times):
- M0 real code: 5 ok.
- M1 sort line deleted: 5 FAILED (`Blocks: B100, B10, B9`).
- M2 sort by key: 5 FAILED.
- M3 sort by handle string: 5 FAILED (`Blocks: B10, B100, B9`).
- M4 reverse number order: 5 FAILED.

The round-01 mutants for status filter, empty JSON and empty line were caught then; the code and these assertions did not change, so they were not run again.

Without mutants: SPEC/README text (document points); MCP (same `cmd_show` as CLI, checked by the test); no file changes (checked by `tree_bytes`).

## Not verified

- Behavior with a redirected registry (`registry` field) was not probed; the change does not touch that path.
