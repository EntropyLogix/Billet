# Handoff: B99, round 02

## Summary

Fixes for D1-D4 of round 01. D1: `--if-version` with a line break or another control character is a usage error before the lookup. D2: new test for a wrong V with `--release` on a closed issue. D3: no code change. D4: the right test name below.

## Changes

- `src/text.rs`: `TextKind::Version` refuses an empty value, and a value with a line break or another control character (same `line_break` check as notes), with `--if-version needs the version from blt show`. CLI and MCP use this check.
- `tests/cli.rs`: `if_version_errors_come_in_the_set_order` gets the values `"abc\nNext: blt close B1"`, a tab and a carriage return, for a known ID and for an unknown ID (`B999`). New test `closed_issue_with_an_old_version_is_refused_with_release`. `mcp_update_checks_the_version` gets a value with a line break.
- `SPEC.md`: the usage error covers a value with a line break or another control character.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: line break, tab, CR give exit 2, exact usage text, tree unchanged, also with an unknown ID | `tests/cli.rs:21315` `if_version_errors_come_in_the_set_order`: asserts exit 2, `usage_stderr("update", "--if-version needs the version from blt show")`, empty stdout, `tree_bytes` equal. Mutant (check cut back to `is_empty()`): `cargo test version` failed. |
| D1: MCP | `tests/cli.rs:21410` `mcp_update_checks_the_version`: `if_version: "a\nb"` gives `isError` true, text without `blt: `, tree unchanged. |
| D2: closed issue, wrong V, `--release` new and current | `tests/cli.rs:21252` `closed_issue_with_an_old_version_is_refused_with_release`: exit 1, exact three-line stderr (`refusal`), empty stdout, `tree_bytes` equal, for `2.0` and `1.0`. |
| D3: invalid `--number` text stays a usage error | No code change. `tests/cli.rs` `if_version_errors_come_in_the_set_order` still asserts `update ID --number x1 --if-version WRONG` equals `update ID --number x1`; test passes. Not listed under Disputed. |
| D4: `Write:` line test | `loop_linked_worktree`, `tests/cli.rs:9600`: asserts `({rooted}update {proposal} --body - --if-version V)`. |

## Contract notes

- CA1: not done. `design.md` belongs to the designer. The person decided no designer session; the description wins (`round-01/decision.md`, Rejected points).

## Checks run

- `cargo fmt --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked`: pass (13 lib, 232 cli, 0 failed).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b99
Branch: b99-refuse-a-description-update-over-a-newer-change
Fingerprint: HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff 04db17b1b84f untracked e69de29bb2d1
Change: 8ae4ed9efd83e948d362fbd6be4548b2ade2016c
