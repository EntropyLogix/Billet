# Handoff: B187, round 01

## Summary

`hold::acquire` now creates the hold file atomically. Two acquires that start together give one guard and one refusal.

## Changes

- `src/hold.rs` (`acquire`, lines 148-208): write the record to a new temporary file (`create_new`, sync), then publish it with `fs::hard_link` to `.blt/.hold.tmp-hold`. The link fails with `AlreadyExists` when a hold exists, so only one acquire can win. The loser reads the existing hold and gets the active or left-behind error. A left-behind hold now fails acquire instead of being replaced. The temporary file is removed in all paths.
- `tests/cli.rs` (`number_hold_refuses_a_second_sync_receive_and_contribute`, lines 3230-3268): added 16 rounds where two threads call `hold::acquire` from a barrier. Each round must have one `Ok`, one active hold error, and the hold removed on guard drop.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Change: create is atomic; fail if exists | `src/hold.rs:148-208`: `OpenOptions::create_new` for the temporary file, then `fs::hard_link(&tmp, &hold)` at line 179; `AlreadyExists` is handled at lines 188-202. |
| Done when: two acquires together, one refuses | `tests/cli.rs:3230-3268` in `number_hold_refuses_a_second_sync_receive_and_contribute`. Before the fix, the same case failed at round 0: `left: 2`, `right: 1` (both acquires succeeded). After the fix, `cargo test --locked --test cli number_hold_refuses_a_second_sync_receive_and_contribute` passes; `cargo test --locked` passes. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked`: pass. 715 tests passed, 1 ignored (cli: 621 passed in 51.43s; loop_prompts: 23 passed in 25.44s). The new case is inside an existing test; the test count is unchanged.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b187
Branch: b187-make-the-number-hold-atomic-at-acquire
Fingerprint: HEAD 473ed1dc807b7183a028f6142441152c9b81c999 diff 19bc3ac55a2a untracked e69de29bb2d1
