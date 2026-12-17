# Handoff: B187, round 02

## Summary

Round 01 lead-1 applied: `hold::acquire` keeps the stop on a left-behind hold, a new test checks the message and that the hold file stays, and `loop/README.md` says sync, receive and contribute stop on a left-behind hold.

## Changes

- `tests/cli.rs` (`number_hold_acquire_refuses_a_left_behind_hold`, lines 3271-3287): writes a hold file with `pid: 999999999`, calls `billet::hold::acquire`, expects `a number hold is left behind: blt-loop receive 7 since 2026-01-02T03:04:05Z (process 999999999)`, and checks the file is unchanged.
- `loop/README.md` (lines 555-557): added that `blt-loop sync`, `blt-loop receive N` and `blt-loop contribute ID` stop on a left-behind hold with `a number hold is left behind: <command> since <started> (process <pid>)`.
- `src/hold.rs`: no change in round 02; lines 188-202 keep the left-behind stop.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| lead-1: keep stop on left-behind hold | `src/hold.rs:188-202`: on `AlreadyExists` from `fs::hard_link`, when the hold is not active, `acquire` returns `a number hold is left behind: ...`. |
| lead-1: new test expects message and hold stays | `tests/cli.rs:3271-3287` (`number_hold_acquire_refuses_a_left_behind_hold`): calls `billet::hold::acquire` on a hold file with `pid: 999999999`, asserts the exact error and `fs::read_to_string(&hold_path) == record`. `cargo test --locked --test cli number_hold_acquire_refuses_a_left_behind_hold -q`: 1 passed. |
| lead-1: mutant fails test | Mutant: on an inactive hold in `src/hold.rs`, remove the hold and continue instead of returning the left-behind error. `cargo test --locked --test cli number_hold_acquire_refuses_a_left_behind_hold -q`: FAILED, panic `called Option::unwrap() on a None value` at `tests/cli.rs:3281:10` because `acquire` returned `Ok`. Source restored. |
| lead-1: README line | `loop/README.md:555-557`: `blt-loop sync`, `blt-loop receive N` and `blt-loop contribute ID` stop on a left-behind hold with the same message. |
| lead-2 | Accepted with no code change; noted in the issue: `hold::acquire` needs a file system with hard links. |
| Done when: two acquires together, one refuses | `tests/cli.rs:3230-3268` in `number_hold_refuses_a_second_sync_receive_and_contribute`; full test suite passes. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked`: pass. 716 tests passed, 1 ignored (cli: 622 passed, 1 ignored; loop_prompts: 23 passed).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b187
Branch: b187-make-the-number-hold-atomic-at-acquire
Fingerprint: HEAD 473ed1dc807b7183a028f6142441152c9b81c999 diff 83f79d167a0e untracked e69de29bb2d1
Change: 95dae47463d99517902a87bead0858ab958a901f
Change base: 473ed1dc807b7183a028f6142441152c9b81c999
Change tree: 5baba1954ecc3771beb2d1cc36d8cbc644260ba5
