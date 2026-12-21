# Handoff: B237, round 01

## Summary

Test 1, `loop_cruise_role_lists_usage_limit_and_agent_identity`: the cause is in the test. Its order rested on the 3 second sleep `CRUISE_WAIT_BEFORE_LIMIT`. The test now opens a gate file after it sees the running line and changes the role. The agent waits at that gate before it prints its usage limit.

Test 2, `loop_engine_accepted_closed_repeat_runs_have_one_start_per_role`: the cause is in the code. At the end of a work run, the engine driver and `session wait` both write `state=ended` into the same state files. Both used the same fixed temp names `run.loop-tmp` and `roles.loop-link` without a lock. One process removed the other's temp file with its rename, and the other got `No such file or directory (os error 2)`. State writes now take a per-directory lock on Unix. The lock uses the directory file, so it makes no new state files. Windows code is unchanged.

## Changes

- `src/loop/session_state.rs`: add a per-directory write lock for `set_value`, `set_run_value` and `publish_writes`. `publish_writes` locks all target directories in sorted order.
- `src/loop/engine.rs`: use the same write lock in `progress_set`, `progress_clear_prefix` and `write_ids`.
- `tests/cli.rs`: in `loop_cruise_role_lists_usage_limit_and_agent_identity`, replace `CRUISE_WAIT_BEFORE_LIMIT=3` with a gate file `identity-limit-open`. The test writes that file after the `Changed:` assertion.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Test 1 cause is in the test | `tests/cli.rs:71441-71448` patches the claude script to wait for `$FAKE_DIR/identity-limit-open` and removes `CRUISE_WAIT_BEFORE_LIMIT`; `tests/cli.rs:71473` opens the gate after `Changed: ... running: dev (claude)`. No sleep sets the order. |
| Test 1 passes three times in a row on billet-mac | `sh tmp/remote-test.sh billet-mac /config/workspace/Billet-b237 'for i in 1 2 3; do cargo test --locked --test cli -- loop_cruise_role_lists_usage_limit_and_agent_identity \|\| exit 1; done'`: 3 passed, 0 failed each run (12.84s, 12.62s, 12.24s); log `tmp/remote/billet-mac-20261221-060303.log`. |
| Test 2 cause is in the code | `src/loop/session_state.rs:230-267,615-623,873-889` and `src/loop/engine.rs:326-331,446-454,1805-1809`: state writes read and write under the directory lock, and `publish_writes` locks every target directory. Before the fix, `tmp/remote/billet-mac-20261220-232218.log` shows four `session wait` panics with `blt-loop: No such file or directory (os error 2)` at `tests/cli.rs:8795`. |
| Test 2 passes three times in a row on billet-mac | `sh tmp/remote-test.sh billet-mac /config/workspace/Billet-b237 'for i in 1 2 3; do cargo test --locked --test cli -- loop_engine_accepted_closed_repeat_runs_have_one_start_per_role \|\| exit 1; done'`: 3 passed, 0 failed each run (51.40s, 52.95s, 54.66s); log `tmp/remote/billet-mac-20261221-060353.log`. |
| Existing failure-injection and snapshot tests still pass | `cargo test --locked --quiet --test loop_prompts`: 23 passed. `cargo test --locked --quiet --test cli -- loop_cruise_failed_profile_write_keeps_state loop_cruise_failed_multi_write_and_wait_write_keep_state loop_cruise_failed_new_start_keeps_old_run_and_events`: 5 passed with the two target tests. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 + 80 + 887 (1 ignored) + 23 passed, 0 failed.
- `cargo +1.89 test --locked --quiet`: exit 0; same counts, 0 failed.
- `git diff --check`: exit 0.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b237
Branch: b237-make-two-cruise-tests-pass-on-macos
Fingerprint: HEAD f6f7383cf0295305d50595c9ecf36d80ac7021a8 diff 51ce4bcb69a1 untracked e69de29bb2d1
