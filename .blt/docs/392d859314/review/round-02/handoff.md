# Handoff: B127, round 02

## Summary

`receive` uses `blt show --json` to read the base issue's status. A known issue that is not proposed does not need consent.

## Changes

- `loop/bin/loop` reads the exact issue file from the fetched base into a temporary registry. It stops if `blt` cannot read that issue.
- `tests/cli.rs` puts U+00A0 before the colon in the base issue's `status` key.
- `loop/README.md` keeps the rule from round 01: a new issue or a proposal needs `yes` before the audit.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: Known issue that is not proposed | `tests/cli.rs:26833`: `blt show --json` reads `status` as `open` with U+00A0 before the colon, and `blt check` passes. `receive` runs without input, does not ask, and merges the pull request in the local test. A pull request with no issue also merges without asking. |
| New issue with `yes` | `tests/cli.rs:26557`: shows the title and both lines of the description, asks the given question, writes audit reports, and merges. |
| New issue with no answer | `tests/cli.rs:27252`: closed input gives a `Next:` line. No audit runs, no reports stay, the fork keeps its old tip, and CI approval and merge are not called. |
| Issue proposed in the base | `tests/cli.rs:26927`: the fork's approval does not skip the question, and `no` stops before the audit. |

## Contract notes

None.

## Checks run

- The D1 test fails with the round 01 shell code: it asks for consent and exits 2. This probe used the worktree script in error. The fixed script was restored byte for byte, and `git status --short` showed only the three expected files.
- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`, and `cargo clippy --locked --all-targets --quiet -- -D warnings`: pass.
- `cargo test --locked --quiet --test cli loop_receive_`: 9 pass.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: 13 library and 323 CLI tests pass on each.
- Live GitHub: not verified. The receive tests use local remotes and a fake `gh`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b127
Branch: b127-ask-the-owner-before-taking-a-new-issue-from-a-fork-as-the-contract
Fingerprint: HEAD 19277ac7926e899834a2946ebbf1f39a27ae9e11 diff 4f3093492bc1 untracked e69de29bb2d1
