# Handoff: B257, round 01

## Summary

Named the shared 540-second wait default and documented both wait environment
variables.

## Changes

- Added `DEFAULT_WAIT_SECONDS_UNDER_TEN_MINUTE_AGENT_FOREGROUND_SHELL_LIMIT`
  in `src/loop/engine.rs` with the 540-second default.
- Used the constant for `BLT_LOOP_WAIT`, `BLT_LOOP_CLOSE_WAIT`, and the default
  `session wait` limit text.
- Documented both environment variables and their 540-second default in the
  README.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Shared default | `rg -n "540|DEFAULT_WAIT_SECONDS_UNDER" src/loop/engine.rs src/loop/close_lock.rs src/loop/session.rs` shows 540 only in the named constant and all three call sites use that constant. |
| Environment variables | `rg -n "BLT_LOOP_WAIT|BLT_LOOP_CLOSE_WAIT" README.md` shows both documented with their default and purpose. |
| Behavior | The existing suite passed after the refactor. A new behavior test was not needed because the change only replaces equivalent default expressions. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check`
- `cargo test --locked` (14 library, 80 loop, 902 CLI, and 23 prompt tests passed; 1 ignored)
- `cargo clippy --locked --all-targets -- -D warnings`

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b257
Branch: b257-name-the-default-wait-limit-of-blt-loop
Fingerprint: HEAD 3e13f3f7f812705f663ba844029d1d024b7abc28 diff 8d611e9043b6 untracked e69de29bb2d1
