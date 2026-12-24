# Handoff: B280, round 01

## Summary

Added a test that `--wake 7` waits 420 seconds and fixed repeated steps when a new run starts while a wait writes its return.

## Changes

- `src/loop/cruise.rs`: added `wait_mode_uses_the_given_wake_minutes`.
- `src/loop/engine.rs`: `lock_cruise_end_for_replace` takes the read guard before the end lock and returns both; added the test gate `BLT_LOOP_TEST_WAIT_WRITE_GATE` in `print_peeked_in_run`.
- `src/loop/cruise.rs`: a new run start holds the read guard through the old end output and the publish.
- `tests/cli.rs`: added `loop_cruise_wait_prints_each_step_once_when_a_new_run_starts_as_it_writes`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. `wait_mode` with `Wake::Minutes(7)` waits 420 s | `src/loop/cruise.rs:3044` `wait_mode_uses_the_given_wake_minutes` asserts `Some(Duration::from_secs(420))`. With `wait_mode` changed to use 50 for every value, `cargo test --locked wait_mode_uses_the_given_wake_minutes` failed at `src/loop/cruise.rs:3056:9`: `left: Some(3000s)`, `right: Some(420s)`. |
| 2. Each step prints once when a new run starts while a wait writes its return | `tests/cli.rs:87772` `loop_cruise_wait_prints_each_step_once_when_a_new_run_starts_as_it_writes` pauses the wait before its write, stops the run, starts a new run, and checks that the step, usage limit and `Run ended: ` lines each print once. Before the fix, `cargo test --locked loop_cruise_wait_prints_each_step_once_when_a_new_run_starts_as_it_writes -- --exact --nocapture` failed at `assert_eq!(all.matches(&step).count(), 1, ...)`: `left: 2`, `right: 1`, and printed `Step: dev B1, agent claude, round 01, handoff written` and `Step: dev B1, agent claude, round 01, usage limit` twice. Cause: the wait wrote its output while it held the read guard but before it moved the offset, and `lock_cruise_end_for_replace` took only the end lock. Fix: `src/loop/engine.rs:1881` takes and returns the read guard, and `src/loop/cruise.rs:2630` holds it until `src/loop/cruise.rs:2735`, after the old end output and the publish. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: pass.
- `cargo test --locked --quiet`: exit 0; 1074 passed and 1 ignored in `tests/cli.rs`, 23 passed in `tests/loop_prompts.rs`, 184 passed in `blt-loop`, 14 passed in `lib`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b280
Branch: b280-test-the-wake-minutes-and-stop-repeated-steps-when-a-run-starts-during-a-wait
Fingerprint: HEAD 99fc27613cc210008cc2e508f456bc9878f9b32a diff 4d25d23c5a12 untracked e69de29bb2d1
Change: 6d1d3f0b99be5b3eb19b077bddc3c6d1325bceb1
Change base: 99fc27613cc210008cc2e508f456bc9878f9b32a
Change tree: d8e7e5214470585fb7161852722a1c63f3375207
