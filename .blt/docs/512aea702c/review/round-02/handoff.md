# Handoff: B257, round 02

## Summary

Added focused regression tests for all three default wait paths from the round-01 finding.

## Changes

- Kept the shared named default at 540 seconds and used it for cruise waits, close waits and omitted session wait timeouts.
- Added pure fallback helpers so tests can check the missing environment value and omitted timeout without sleeping.
- Documented both environment variables and their default in the README.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 shared default | `src/loop/engine.rs:17` defines the named 540-second constant. `engine.rs:1631-1638`, `close_lock.rs:127-135` and `session.rs:2182-2188,2305-2312` use it. |
| D2 environment controls | `README.md:758-761` names `BLT_LOOP_WAIT` and `BLT_LOOP_CLOSE_WAIT`, their scopes and their 540-second default. |
| D3 unchanged behavior | `cargo test -q` passed with 902 passed, 1 ignored and 23 additional unit tests passed. `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `git diff --check` passed. |
| round-01 finding, shared-default case group | `engine::tests::wait_seconds_uses_the_named_default_without_an_environment_value`, `close_lock::tests::wait_duration_uses_the_named_default_without_an_environment_value` and `session::wait_tests::session_wait_uses_the_named_default_when_timeout_is_omitted` all passed. With the named constant temporarily changed to 541, the same command failed all three tests with 541 versus 540. |

## Contract notes

None.

## Checks run

- `cargo fmt`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test -q`
- `git diff --check`
- `blt-loop fingerprint`

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b257
Branch: b257-name-the-default-wait-limit-of-blt-loop
Fingerprint: HEAD 3e13f3f7f812705f663ba844029d1d024b7abc28 diff bf4f2ca590bc untracked e69de29bb2d1
Change: 3d1350ca09eaf3fec38c040d2ba7eef7ac09f7a4
Change base: 3e13f3f7f812705f663ba844029d1d024b7abc28
Change tree: 87ac7bb2a1d5b572c899b30681caf76d367fc0e8
