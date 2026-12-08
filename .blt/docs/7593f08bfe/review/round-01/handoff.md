# Handoff: B133, round 01

## Summary

`sync` prints one `Dropped:` line for each issue whose local commits it drops because the issue is closed upstream. The person chose to go on without a designer review.

## Changes

- `loop/bin/loop`: Count each dropped commit once per issue key. Read the local number before `main` moves. Print the count, local number, key, and upstream number after `Main:`.
- `tests/cli.rs`: Check the line when the numbers differ. Check that a shared commit that stays does not count.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| One line per issue with the count, local number, key, and upstream number | `tests/cli.rs:24608-24617` checks the full list of `Dropped:` lines. It expects only `Dropped: 3 commits of B3 (KEY): closed upstream as B4`, with the actual key in place of `KEY`. Two docs in one commit count once. Before the fix, the test found no `Dropped:` lines. |
| Count dropped commits, not commits that stay | `tests/cli.rs:24655-24667` checks that no `Dropped:` line appears when the shared commit stays and the other issue is kept. |
| README gates pass | All four commands under `Checks run` from README Development passed. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check`: passed.
- `cargo test --quiet --locked --test cli loop_sync_`: 13 passed.
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: passed.
- `cargo test --quiet --locked --lib --test cli`: 13 library and 331 CLI tests passed.
- `cargo +1.89 test --quiet --locked`: full suite passed (13 library and 331 CLI tests).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b133
Branch: b133-name-the-issues-that-sync-dropped-as-closed-upstream
Fingerprint: HEAD f3ae6f58eca9597a093c6fb6e659316cb9334bcd diff 89c9c1fed665 untracked e69de29bb2d1
Change: 7867bdc71bad083d6e7aeb026ce44d2dc324e63f
