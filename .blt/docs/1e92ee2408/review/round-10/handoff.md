# Handoff: B112, round 10

## Summary

The person changed the contract: submodules are out of scope (replaces D1 of round 09). With a gitlink the closer refuses as before B112 (main checkout) or runs the gates again (branch mode). The code that checks submodule contents is removed.

## Changes

- `loop/bin/loop`: removed `check_submodule_commits` and its two calls; removed the submodule walk from `main_gate_tree_state` (flat walk now). New `has_gitlink`: true when the index or a given tree has a 160000 entry (or git fails). Main: `main_code` sets `main_forward=no` when old HEAD, new HEAD or the worktree tree has a gitlink, so the fingerprint must equal the handoff (refusal as before). Branch: `--check-base` says `Gates: run again` when HEAD0, GATED, NEW, the branch tip or the worktree index has a gitlink.
- `loop/roles/closer-branch.md`, `loop/README.md`: the submodule sentence removed from the role; the README states the rule.
- `tests/cli.rs`: removed the submodule-content tests and the in-submodule case of the gate bytes test; added `loop_closer_main_refuses_a_forward_move_with_a_submodule` and `loop_closer_branch_runs_the_gates_again_with_a_submodule`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Main checkout with a submodule refuses a moved HEAD | `loop_closer_main_refuses_a_forward_move_with_a_submodule`: a .blt-only commit after the handoff is refused (control: `loop_closer_main_accepts_a_blt_only_forward_move`); handoff and status unchanged |
| Branch mode with a submodule runs the gates again | `loop_closer_branch_runs_the_gates_again_with_a_submodule`: `Gates: run again` before and after the saved pass |
| Submodule content code removed | `grep -n check_submodule_commits loop/bin/loop` has no match |
| Other B112 tests | `cargo +1.89 test --locked`: all pass |

## Contract notes

## Checks run

`cargo fmt --all -- --check`: ok. `cargo clippy --locked --all-targets -- -D warnings`: ok. `cargo +1.89 test --locked`: 306 passed, 0 failed (default TMPDIR). `sh -n loop/bin/loop`: ok.

## Disputed

None.

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b112
Branch: b112-check-in-blt-loop-if-the-closer-can-go-on-when-main-moved
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff 8e10c8ccdb02 untracked e69de29bb2d1
Change: 25142fd8bd8793f9beeee53a69c6316bd6e7c492
