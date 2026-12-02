# Audit: B60, round 01 (lead)

## Verdict

changes needed: the behavior and gates are correct; one test gap (lead-1) and one small doc format point (lead-2).

## Code state

`Code:` from blt-loop: matches the handoff (HEAD 64ce6e1, diff 69e9c06ea6c6, untracked e69de29bb2d1). Read as `git diff` in /config/workspace/Billet-b60: README.md, SPEC.md, src/commands.rs, tests/cli.rs.

## Findings

### lead-1 (P3) Test does not reliably check the order of `blocks`

- Where: tests/cli.rs `show_lists_the_issues_an_issue_blocks`; src/commands.rs:2239 (`waiting.sort_by(...)`).
- Problem: SPEC.md:218-222 says the handles are "sorted by number". `snap.issues()` gives issues in `BTreeMap` order of the random key (src/check.rs:128, 166). The test has only two waiting issues (`b`, `c`), so key order equals number order in about half of the runs. A mutant that removes the sort passes the test.
- Reproduce: in a copy of the worktree, delete the line `waiting.sort_by(|a, b| (a.number, &a.id).cmp(&(b.number, &b.id)));` and run `cargo test -q --test cli show_lists_the_issues_an_issue_blocks` 8 times: 5 ok, 3 FAILED. The mutant "sort by key" (`a.id.cmp(&b.id)`) is the same.
- Expected: the test fails in every run when `blocks` / the `Blocks:` line is not in number order (for example with waiting issues whose key order differs from number order, or numbers like B2 and B10).

### lead-2 (P3) README line not wrapped

- Where: README.md:446.
- Problem: the new text is joined to an old line of 105 characters; the paragraph around it is wrapped near 78.
- Reproduce: `awk 'length>80{print FNR}' README.md` lists 446; the other long lines are tables, commands, URLs or code.
- Expected: the paragraph at README.md:443-448 is wrapped like the text around it.

## Verified claims

Gates (commands run in /config/workspace/Billet-b60):
- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -q -- -D warnings`: no output, exit 0.
- `cargo test -q`: 11 + 163 passed, 0 failed.

Contract points:
- `blt show` lists the waiting issues, `Blocks:` before `Ready:`: test assertions read; probe: B1 with B2, B10, B11, B12 waiting gives `Blocks: B2, B10, B11, B12` just before `Ready: yes`.
- `blt show --json` has `blocks`: test `show_value(d, &a)["blocks"] == [b, c]`; probe gives `['B2', 'B10', 'B11', 'B12']`; `numbers_follow_the_configured_prefix` has `"blocks":[]`.
- Any status: test (closed `c` and `z`); probe: a `proposed` issue (B12) is listed.
- No line and `[]` when empty: test `!show(z).contains("Blocks:")`, `blocks == []`.
- MCP: test calls MCP `show` and gets `[b, c]`; the MCP tool runs `cmd_show` (src/commands.rs:1011).
- No issue file changes: test compares `tree_bytes(.blt)` before and after `show`; code only reads `snap`.
- SPEC.md and README.md: diff read; text matches the code (handles, number order, position, `[]`).

Mutants (copy of the worktree in tmp/, deleted after):
- M1 list only not-closed issues: caught.
- M2 no sort: not caught in 5 of 8 runs (lead-1).
- M3 JSON `blocks` always `[]`: caught.
- M4 `Blocks:` line also when empty: caught.
- M5 sort by key, not number: caught in one run only by chance; same weakness as M2 (lead-1).

Without mutants: SPEC/README text (doc point); MCP (same function as CLI, checked by the test); no file changes (checked by `tree_bytes`).

Edge case: a dependent issue file with conflict markers is left out of `Blocks:` with no warning (probe). This matches SPEC.md:219 ("every usable issue"); `blt check` reports such files. Not a finding.

## Not verified

- Behavior with a redirected registry (`registry` field) was not probed; the change does not touch that path.
