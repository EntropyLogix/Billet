# Handoff: B112, round 07

## Summary

The main closer checks tracked file bytes in initialized submodules before
it saves a gate pass and before finish.

## Changes

- Read tracked paths in submodules, including nested submodules, without
  writing their indexes. Skip `.blt` and hash file bytes without Git filters.
- Test the same LF and CRLF gate input in the main tree and in a local
  submodule with `diff.ignoreSubmodules=all`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 06 D1: submodule bytes at save and finish | `tests/cli.rs:15029-15156`: CRLF fails the gate with the same Git blob, submodule commit, and outer fingerprint. Save and finish refuse, keep both indexes and HEAD intact, and leave the issue in review. A new pass on different LF bytes lets finish close. Before the fix, the test failed because the stale save exited 0. |
| Main moves only in `.blt` | `tests/cli.rs:14751,14801` name the commits and keep gates valid after a registry commit or merge; `:15214` closes after a late registry commit. |
| Main moves with changes outside `.blt` | `tests/cli.rs:14858,14887` name the code change, require a new pass, and check that a failed gate stops finish. `:14824,15236` cover a merge and code changed back. |
| Main diff, untracked files, or ancestry changed | `tests/cli.rs:15302,15331` check that close refuses a changed diff, changed untracked files, and a diverged HEAD. |
| Branch base check and save | `tests/cli.rs:14524,14635,14673` check registry and code moves, the commit list, the saved base, a gitlink change hidden by Git settings, and a stale pending tip. `loop/roles/closer-branch.md:12-21` gives commands with no hash to copy. |
| Main tree gate inputs | `tests/cli.rs:14958,15023` check late edits, raw bytes hidden by a clean rule, a new pass, and staged changes kept out of the close commit. |
| Rejected point: check for a later revert of accepted code | The round changes only the gate snapshot in `loop/bin/loop:1560-1608`. It does not change `accepted_on_main`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check "$(git merge-base main HEAD)"`, and
  `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
- With the default `TMPDIR`, `cargo test --locked --quiet --lib --test cli`
  and `cargo +1.89 test --locked --quiet` each passed 13 library tests
  and 306 CLI tests.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b112
Branch: b112-check-in-blt-loop-if-the-closer-can-go-on-when-main-moved
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff d1c4a0710264 untracked e69de29bb2d1
