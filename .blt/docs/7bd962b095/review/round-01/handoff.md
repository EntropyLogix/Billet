# Handoff: B149, round 01

## Summary

The supervisor (`work`) and the closer print `Proposals added:` with uncommitted proposed issues, or `none`. The closer commits the proposal files with the issue files.

## Changes

- `src/loop/proposals.rs`: find uncommitted issue files in `.blt/open/` with status `proposed` and format their IDs.
- `src/loop/config.rs`: expose the issue prefix.
- `src/loop/work.rs`: print `Proposals added:` in the supervisor header.
- `src/loop/close.rs`: print `Proposals added:` in the closer header and finish output, and commit the proposal files with the issue files.
- `src/loop/session.rs`, `src/loop/session/worker.rs`: include the `Proposals added:` line in closer session results.
- `tests/cli.rs`: tests for supervisor and closer output and commit.
- `tests/snapshots/loop/{work,close}/*/expected.json`: expect the new line.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Supervisor prints added proposals | `tests/cli.rs:11453` `loop_work_lists_proposals_added_by_roles`; asserts `Proposals added: <proposal>` in `work` output. |
| Closer prints and commits added proposals | `tests/cli.rs:19194` `loop_closer_commits_and_lists_added_proposals`; asserts the line in `close` and `close --finish`, the proposal file in `HEAD`, and the unrelated open issue still untracked. |
| No added proposals prints `none` | Snapshot expectations at `tests/snapshots/loop/work/run/expected.json`, `tests/snapshots/loop/close/branch/expected.json`, and other updated snapshots. |
| Gates pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`: 576 passed, 1 ignored, 0 failed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked`: pass (576 passed, 1 ignored).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b149
Branch: b149-list-and-commit-the-proposals-that-a-loop-added
Fingerprint: HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff 4b054444d1c3 untracked e3f2c7ee02ec
