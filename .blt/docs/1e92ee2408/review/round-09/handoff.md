# Handoff: B112, round 09

## Summary

The closer stops if an initialized submodule is at the wrong commit,
even when Git hides the mismatch.

## Changes

- In the main checkout, check changed gitlinks before making the list of
  accepted files or checking the gates.
- In a linked worktree, check the submodules against the branch tip
  before a base check or a save. Name the submodule and tell the closer
  how to check again. The closer does not copy a Git hash.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 08 D1: main has a stale submodule | `tests/cli.rs:14701`: the diff and untracked parts still match under `diff.ignoreSubmodules=all`. Close names the module and stops with no steps, no file list update, and no gate state. HEAD and the issue stay the same. At the new commit, the list and commit contain only `code.txt`. The gate that passed on the old commit fails on the new one, and finish refuses. |
| Round 08 D2: the branch has a stale submodule | `tests/cli.rs:14796`: after rebase, the check names the module and stops before saving any gate state. At the new commit, the check asks for gates. A move back to the old commit makes the save fail without changing GATED, HEAD, or the issue. After a fresh check and pass at the new commit, the saved base is the new main commit. `loop/roles/closer-branch.md:12-19` gives the retry steps without a hash. |
| Round 07 D1: an old save cannot use a new check | `tests/cli.rs:14906` checks the old and fresh saves on a linked worktree. `tests/cli.rs:15302` checks the old save and finish in main mode when Git hides changed gate bytes, then checks a fresh pass. |
| Main moves only in `.blt` | `tests/cli.rs:15019,15069,15501`: the gates stay valid after a registry commit or merge, and finish goes on after a late registry commit. The check names the new commits. |
| Main moves with changes outside `.blt` | `tests/cli.rs:15092,15126,15155,15523`: the check names the new commits and asks for gates. A failed gate blocks finish; a fresh pass lets finish go on. A later revert does not hide a code change. |
| Main diff, untracked files, or ancestry changed | `tests/cli.rs:15589,15618`: close refuses a changed diff, changed untracked files, and a HEAD that did not move forward. |
| Branch base check and save | `tests/cli.rs:14519,14630`: the base check names the commits and keeps a pass for `.blt` changes only. A code or gitlink change needs a new pass. Once saved, the next check uses the new base. |
| Rejected point: check for a later revert of accepted code | This round does not change `accepted_on_main`. `tests/cli.rs:15550` still passes. |

## Contract notes

None.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check "$(git merge-base main HEAD)"`, and
  `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
- `cargo test --locked --quiet --test cli refuses_a_stale_initialized_submodule`
  passed both new tests.
- With the default `TMPDIR`, `cargo test --locked --quiet --lib --test cli`
  and `cargo +1.89 test --locked --quiet` each passed 13 library tests
  and 308 CLI tests.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b112
Branch: b112-check-in-blt-loop-if-the-closer-can-go-on-when-main-moved
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff 404cd9b0570a untracked e69de29bb2d1
