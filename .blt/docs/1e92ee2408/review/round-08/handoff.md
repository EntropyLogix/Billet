# Handoff: B112, round 08

## Summary

The closer can save a gate pass only with the command from the current
check. A new check does not take the pass from an old gate run.

## Changes

- Print the full save command with a check ID when gates must run.
- Match the check ID and the checked inputs before saving a pass in
  either mode. The closer does not copy a Git hash.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 07 D1: main save | `tests/cli.rs:15058,15153-15203`: the gate passes on LF, fails on CRLF in a submodule, and the outer fingerprint stays the same. After a new check, the old save and finish still refuse. The indexes and HEAD stay the same and the issue stays in review. A new check and pass let finish close the issue. |
| Round 07 D1: branch save | `tests/cli.rs:14736-14775`: a gate passes on one base and fails after a new rebase. A new base check does not let the old command save the pass. The base check still asks for gates. After a fix, a new check and pass save the new base. |
| Main moves only in `.blt` | `tests/cli.rs:14780,14830,15262`: a registry commit or merge keeps the gates valid; a late registry commit does not stop finish. The check names the new commits. |
| Main moves with changes outside `.blt` | `tests/cli.rs:14853,14887,14916,15284`: the check names the new commits and asks for gates, including when a later commit undoes a code change. A failed gate leaves finish blocked; a fresh pass lets it go on. |
| Main diff, untracked files, or ancestry changed | `tests/cli.rs:15350,15379`: close refuses each change to the diff or untracked files and a HEAD that did not move forward. |
| Branch base check and save | `tests/cli.rs:14519,14630`: a registry move keeps the gates valid; a code move or gitlink change asks for a new pass; the check names the new commits and a save keeps the new base. `loop/roles/closer-branch.md:12-21` has no Git hash to copy. |
| Main tree gate inputs | `tests/cli.rs:14987,15052,15209`: finish checks late edits and raw file bytes; the closer keeps other staged files out of the close commit and reuses valid gates after the accepted code commit. |
| Rejected point: check for a later revert of accepted code | The fix does not change `accepted_on_main`. `tests/cli.rs:15311` still passes. |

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
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff 6e8a08a6a5e1 untracked e69de29bb2d1
