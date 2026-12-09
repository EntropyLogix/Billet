# Handoff: B127, round 01

## Summary

`receive` asks the owner before it takes a new issue from a fork as the contract.

## Changes

- `loop/bin/loop` checks the issue key and status in the upstream base. It shows the final title and description and waits for `yes` after it checks the candidate and before it starts the audit.
- `loop/README.md` explains the new step. The separate question before posting a comment is unchanged.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| New issue with `yes` | `tests/cli.rs:26557`: shows the title and both lines of the description, prints the question, writes audit reports, and merges with the fake GitHub CLI. |
| New issue with no answer | `tests/cli.rs:27243`: closed input gives a `Next:` line; no auditor runs, no reports stay, the fork branch keeps its old tip, and CI approval and merge are not called. |
| Known issue that is not proposed | `tests/cli.rs:26833`: a known open issue moves to closed and merges with no question and no input. A pull request that uses its own title and text also merges with no question. |
| Issue proposed in the base | `tests/cli.rs:26918`: the question still appears when the fork approves the issue; `no` stops before audit. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check`: pass.
- `cargo fmt --all -- --check` and `cargo clippy --locked --all-targets --quiet -- -D warnings`: pass.
- `cargo test --locked --quiet --test cli loop_receive_`: 9 pass.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: each has 323 CLI tests and 13 library tests pass.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b127
Branch: b127-ask-the-owner-before-taking-a-new-issue-from-a-fork-as-the-contract
Fingerprint: HEAD fe34819a43681cf31cc05ce08e43a6f9dbe69348 diff 6dc6a50c2a69 untracked e69de29bb2d1
