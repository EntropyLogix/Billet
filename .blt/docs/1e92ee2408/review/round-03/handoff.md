# Handoff: B112, round 03

## Summary

The branch base check now sees changes to submodule entries outside `.blt`, even when Git is set to hide them. All README checks pass with `TMPDIR` unset.

## Changes

- Pass `--ignore-submodules=none` in the branch base check. Keep the `.blt` path rule and the saved gate base.
- Test a move of `main` that adds only a submodule entry after the closer saves a gate result.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 02 D1: branch check counts a submodule change | `tests/cli.rs:14634-14668` saves the gate result, sets `diff.ignoreSubmodules=all`, and verifies that the only new path is `deps/lib`. After the rebase, line 14667 expects `Gates: run again`. It failed with `Gates: still valid` before the fix and passed after it. |
| Main moves; gate choice and commit names | `tests/cli.rs:14750` checks a `.blt`-only move, lists the commit, and closes without another gate run. `:14857` checks a code move, lists the commit, and follows the stop and continue steps. `:14883` and `:14910` still ask for gates after a code revert. |
| Main refuses a changed diff, new files, or a different history | `tests/cli.rs:14946` and `:14975` check the refusals and that no `Change:` line is written. |
| Branch gate choice and saved base | `tests/cli.rs:14512` and `:14518` check `.blt`-only and code moves, saving the new base, and the list from that base. `loop/roles/closer-branch.md:12-18` gives commands without hashes to copy. |
| Round 01 D1: registry merge and merge that drops code | `tests/cli.rs:14800` keeps gates valid and lists both commits after a registry merge. `:14823` asks for gates again when the merge drops audited code. |
| Round 01 D2: new tip on the same base | `tests/cli.rs:14719-14732` amends only the commit message and checks that `--gates-passed` refuses to save. |
| Round 01 D3: commit list labels | `tests/cli.rs:14576` checks the branch list from the gate base. `:14811` checks the main list from the handoff. |

## Contract notes

None.

## Checks run

- `cargo test --locked --quiet --test cli loop_closer_branch_requires_gates_for_an_ignored_submodule_change -- --exact`: failed at the last check before the fix, then passed.
- With `TMPDIR` unset, `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `sh -n loop/bin/loop`, and `git diff --check "$(git merge-base HEAD main)"` all passed.
- With `TMPDIR` unset, `cargo test --locked --quiet --lib --test cli` and `cargo +1.89 test --locked --quiet` each passed 13 library tests and 300 CLI tests, with no failures.

## Disputed

None.

## Unrelated problems recorded

B114 tracks the earlier failure at `tests/cli.rs:12462` with `TMPDIR` under `/config/workspace`. It also failed on the unchanged base in round 02. It passes with `TMPDIR` unset. B112 does not change that test.

Worktree: /config/workspace/Billet-b112
Branch: b112-check-in-blt-loop-if-the-closer-can-go-on-when-main-moved
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff fcb5aa8a3ee1 untracked e69de29bb2d1
