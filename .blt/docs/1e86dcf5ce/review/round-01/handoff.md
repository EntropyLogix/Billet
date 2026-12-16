# Handoff: B139, round 01

## Summary

Receive now stops before audit, push or merge when a pull request adds a new issue whose number is already used by an issue in the local registry. The local registry is checked in the main checkout, including open and closed files and local changes.

## Changes

- `src/loop/receive/contract.rs`: added `local_number_owner` to find an issue with a given number in the main checkout's `.blt/open` and `.blt/closed` files.
- `src/loop/receive/candidate.rs`: for a new issue (a key not in the base registry), check the target number against the local registry and stop with `Verdict: not merged` and a `Next:` line before renumbering or taking the pull request.
- `tests/cli.rs`: added `loop_receive_stops_for_a_local_issue_with_the_same_number` for a local issue added before receive in untracked open, intent-to-add open and staged closed forms.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Check local registry numbers before taking a pull request with a new issue | `src/loop/receive/contract.rs:441` reads the number header of every issue file in the local registry. `src/loop/receive/candidate.rs:854` runs the check for a new issue before `pc_renumber` and before any push or merge. |
| Do not leave two issues with the same number | `tests/cli.rs:39146` `loop_receive_stops_for_a_local_issue_with_the_same_number` checks that receive fails with `Verdict: not merged` and the local issue message, calls no merge, leaves local main and origin unchanged, and `blt check` still prints `registry is clean`. |
| Test with a new local issue added before receive starts | `tests/cli.rs:39146` adds the local issue in the main checkout after setup and before `receive 7 --no-audit`; it covers `untracked-open`, `intent-open` and `staged-closed`. The test asserts the audit never runs, no push or merge happens, no comment is posted, and the local file, index and status stay as before (`tests/cli.rs:39190`-`39224`). |

## Contract notes

No contract notes in the header.

## Checks run

- `cargo fmt --all -- --check` - passed.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` - passed.
- `cargo test --locked --quiet` - passed: 14 lib, 57 loop unit, 603 CLI passed (1 ignored), 23 snapshot tests passed.
- `cargo +1.89 test --locked --quiet` - passed: 14 lib, 57 loop unit, 603 CLI passed (1 ignored), 23 snapshot tests passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b139
Branch: b139-check-local-issue-numbers-before-receive
Fingerprint: HEAD 2a5a1850eeeeb9e6eb0330900f71f6ba2cd8ad6b diff 08480bf3ec64 untracked e69de29bb2d1
Change: 07726457aeb8fa9d06f05b28b6b25e65c552e65d
Change base: 2a5a1850eeeeb9e6eb0330900f71f6ba2cd8ad6b
Change tree: da10ac847c214e6066af7bab5519bd820e0e86d3
