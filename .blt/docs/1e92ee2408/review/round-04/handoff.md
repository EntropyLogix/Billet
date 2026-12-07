# Handoff: B112, round 04

## Summary

In the main checkout, finish stops when new commits change code not covered by the last gate run. A move that changes only `.blt` still lets finish close the issue.

## Changes

- Check the gate base again before finish closes the issue. If the gates are due, list the commits and tell the closer to start `blt-loop close ID` again.
- In main mode, `blt-loop close ID --gates-passed` saves the result for the code that was checked. It refuses if code moved in the meantime. Committing the accepted change alone does not make the gates due again.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 03 D1: stop on a stale main gate result | `tests/cli.rs:14887` starts with committed code and valid gates, adds a code commit with the same diff and untracked parts, and runs the printed finish command. Finish names the commit and leaves HEAD and the issue unchanged, also after a failed gate. Saving the result for a stale check is refused. A fresh pass lets the same finish command close the issue. |
| Main moves only in `.blt` after close starts | `tests/cli.rs:14958` runs the original finish command after the late `.blt` commit and checks that the issue closes without a gate run. |
| Main code move and the accepted code commit | `tests/cli.rs:14858` lists the code commit and asks for gates. A pass is saved before the closer commits the accepted change, and finish closes without a second run. `:15229` checks the other order: the accepted change is committed, main moves, and finish works after a new pass. |
| Main registry-only move, bad diff, untracked files, and different history | `tests/cli.rs:14751` lists the registry commit and closes with valid gates. `:15046` and `:15075` check the refusals and that no `Change:` line is written. |
| Round 01 D1: registry merge, merge that drops code, and revert | `tests/cli.rs:14801` keeps gates valid and lists both commits after a registry merge. `:14824` asks for gates when a merge drops code. `:14980` and `:15007` ask for gates even after a code revert. |
| Branch gate choice and saved base | `tests/cli.rs:14524` checks `.blt` and code moves, then checks that the saved base keeps gates valid. `loop/roles/closer-branch.md:12-18` gives commands without hashes to copy. |
| Round 01 D2 and D3: new tip on the same base and list labels | `tests/cli.rs:14673` changes only the branch commit message and checks that saving without a new check is refused. `:14524` and `:14801` check the branch and main commit list labels. |
| Round 02 D1: submodule entry outside `.blt` | `tests/cli.rs:14635` adds only a submodule entry with `diff.ignoreSubmodules=all` and checks that the branch still asks for gates. |

## Contract notes

None.

## Checks run

- With `TMPDIR` unset, `cargo test --locked --quiet --test cli loop_closer_main` passed 10 tests.
- `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `sh -n loop/bin/loop`, and `git diff --check "$(git merge-base main HEAD)"` passed.
- With `TMPDIR` unset, `cargo test --locked --quiet --lib --test cli` and `cargo +1.89 test --locked --quiet` passed 13 library tests and 302 CLI tests each.

## Disputed

None.

## Unrelated problems recorded

None this round. The B114 test passed with `TMPDIR` unset.

Worktree: /config/workspace/Billet-b112
Branch: b112-check-in-blt-loop-if-the-closer-can-go-on-when-main-moved
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff e8d29cbf1101 untracked e69de29bb2d1
