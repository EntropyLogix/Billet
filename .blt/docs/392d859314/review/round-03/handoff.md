# Handoff: B127, round 03

## Summary

`receive` accepts only `yes` followed by a newline. A NUL byte in the answer now stops the run before audit.

## Changes

- `loop/bin/loop:4572-4578` reads the answer one byte at a time. It stops at the first wrong byte or end of input.
- `tests/cli.rs:27252-27280` checks NUL, trailing space, and a missing newline as well as no answer.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 and no answer | `tests/cli.rs:27252-27280` checks exit 2, `Next:`, no audits or reports, the same fork tip, and no CI approval or merge for each refused answer. `loop_receive_repairs_with_stale_pr_base` passes. |
| New issue with `yes` | `tests/cli.rs:26631-26655` checks the title, both description lines, the exact question, reports, and merge. `loop_receive_merges_a_fresh_issue_pull_request` passes. |
| Known issue that is not proposed | `tests/cli.rs:26833-26895` checks that `blt` reads the base status as `open` with U+00A0 before the colon, and that receive merges without a question. A request with no issue also merges without asking. `loop_receive_open_to_closed_and_title_contract` passes. |
| Base proposal | `tests/cli.rs:26927-26949` checks that approval in the fork does not skip the question and that `no` stops the audit. `loop_receive_asks_for_an_issue_proposed_in_the_base` passes. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`, and `cargo clippy --locked --all-targets --quiet -- -D warnings`: pass.
- `cargo test --locked --quiet --test cli loop_receive_`: 9 pass.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: 13 library and 323 CLI tests pass on each.
- A pipe probe runs the answer check. `yes\nnext\n` leaves `next\n` for the next read. `no\n` stops with exit 2 while the pipe is still open.
- Live GitHub: not verified. The receive tests use local remotes and a fake `gh`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b127
Branch: b127-ask-the-owner-before-taking-a-new-issue-from-a-fork-as-the-contract
Fingerprint: HEAD 19277ac7926e899834a2946ebbf1f39a27ae9e11 diff a162f118975a untracked e69de29bb2d1
Change: 80949ead8228f1b69ae36f9ac8626e4b38a80014
