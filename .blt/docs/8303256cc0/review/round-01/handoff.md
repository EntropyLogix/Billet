# Handoff: B156, round 01

## Summary

Refuse `blt-loop close` when the last handoff `Fingerprint:` line has `HEAD none`. Before this change, `close` passed `none` to Git as a revision and stopped with `fatal: Not a valid object name none`, so the closer never started and the person got no `blt-loop:` refusal and no `Next:` line. The report path that reads the handoff HEAD as a revision now stops before it, the same way.

## Changes

- `src/loop/close.rs`: in `close_checks`, after the recorded HEAD is read, refuse when it is `none`.
- `src/loop/report/proof.rs`: in `code_commits`, return no commits when the recorded HEAD is `none`.
- `tests/cli.rs`: new test `loop_closer_refuses_a_handoff_with_head_none`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `close` refuses on `HEAD none` with a clear message and `Next:` line | `tests/cli.rs` `loop_closer_refuses_a_handoff_with_head_none`: asserts exit code 2, stderr `blt-loop: the repository of B1 had no commit when the code was handed off.` and `Next: a person makes the first commit and hands off again, or closes B1 by hand: blt close B1 --reason TEXT`. |
| refusal has no Git error output | same test: asserts stderr does not contain `fatal: Not a valid object name`. |
| refusal changes nothing in the repository | same test: asserts `git status --porcelain --untracked-files=all` is equal before and after. |
| the report path handles `none` the same way, with no Git error | `src/loop/report/proof.rs` `code_commits` returns `None` when `head0` is `none`, before `git merge-base` runs. Not verified by a dedicated test. |
| README gates pass | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` all pass (514 tests). |

## Contract notes

## Checks run

- `cargo fmt --check` — pass
- `cargo clippy --locked --all-targets -- -D warnings` — pass
- `cargo test --locked` — pass (cli 492, loop_prompts 22, doc-tests 0)

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b156
Branch: b156-refuse-close-when-the-handoff-has-head-none
Fingerprint: HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff f3fda256981f untracked e69de29bb2d1
