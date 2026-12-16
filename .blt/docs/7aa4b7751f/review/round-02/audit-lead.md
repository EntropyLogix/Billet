# Audit: B126, round 02 (lead)

## Verdict

accepted

## Code state

Matches the handoff (HEAD 8c59caa, diff be2336631ee2, untracked cfa7c82c8418).

## Findings

None.

## Verified claims

- D1 (live process of another user is active): `src/hold.rs:32` counts EPERM as running. Test `number_hold_with_a_live_process_of_another_user_is_active` (`tests/cli.rs:2971`) passes. Mutant `result == 0` in a copy: the test fails. Caught.
- D2 (second sync/receive/contribute refuses): test `number_hold_refuses_a_second_sync_receive_and_contribute` (`tests/cli.rs:3036`) passes. Mutant where `acquire` ignores an active hold, in a copy: the test fails. Caught.
- Round-01 contract points: unchanged code; the full suite passes.
- Gates: `cargo fmt --check`, `cargo clippy --locked --all-targets -D warnings`, `cargo test --locked` all exit 0.
- Contract notes: none in the handoff header; none missing.
- Temporary copy removed; the worktree has no new changes.

## Not verified

- `cargo +1.89 test` was not run (claimed in the handoff); the default toolchain passes.
- Windows `pid_running` was not run (Linux only).
