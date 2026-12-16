# Handoff: B126, round 02

## Summary

Round 02 fixes D1 and D2 from the round-01 decision: a hold with the PID of a live process of another user is active; a second `sync`, `receive` or `contribute` refuses while a hold is active.

## Changes

- `src/hold.rs`: on Unix, `pid_running` counts `kill(pid, 0)` with `EPERM` as running.
- `tests/cli.rs`: added `number_hold_with_a_live_process_of_another_user_is_active` and `number_hold_refuses_a_second_sync_receive_and_contribute`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: a hold with the PID of a live process of another user is active, not left behind | `src/hold.rs:32`; `tests/cli.rs:2971` `number_hold_with_a_live_process_of_another_user_is_active` writes a hold with `pid: 1` (live process of root), checks `hold::state` is `Active`, `blt check` prints `registry is clean`, `add` refuses with `a number hold is active: ... (process 1)`, and `add` works after the hold is removed. Mutant `kill(pid, 0) == 0` fails this test. |
| D2: a second `sync`, `receive` or `contribute` refuses while a hold is active | `tests/cli.rs:3036` `number_hold_refuses_a_second_sync_receive_and_contribute` writes an active hold with the test PID, checks `hold::acquire` returns `a number hold is active: ...`, and `blt-loop sync`, `contribute` and `receive` exit 2 with `cannot make the number hold file ...: a number hold is active: ...` and their `Next:` lines; the hold stays unchanged. Mutant where `acquire` ignores an active hold fails this test. |
| Round-01 contract points | Unchanged code; tests re-run in the full suite: `tests/cli.rs:2871`, `:2913`, `:2994`, `:33648`, `:34077`, `:34428`, `:38628`, `:40599`, `:40634`, `:40767`. |
| Gates from the README pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` and `cargo +1.89 test --locked` all exit 0. |

## Contract notes

No contract notes in the header.

## Checks run

- `cargo fmt --all -- --check` - passed.
- `cargo clippy --locked --all-targets -- -D warnings` - passed.
- `cargo test --locked` - passed: 583 CLI (1 ignored), 23 snapshot, all other suites ok.
- `cargo +1.89 test --locked` - passed: 583 CLI (1 ignored), 23 snapshot, all other suites ok.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b126
Branch: b126-hold-issue-numbers-while-receive-sync-or-contribute-runs
Fingerprint: HEAD 8c59caa825ed92826faa479f0ff63e9a3b4a4f5e diff be2336631ee2 untracked cfa7c82c8418
Change: a272091080dba649046112eee8540b84a8763eda
Change base: 8c59caa825ed92826faa479f0ff63e9a3b4a4f5e
Change tree: fea939fb4aca3ff6d65d811547aaaae4000405b6
