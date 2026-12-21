# Handoff: B237, round 02

## Summary

D1: the concurrent state-write regression is now deterministic. A new helper in `tests/cli.rs` makes 8 `blt-loop session stop` writers wait on one gate, then write the same 4 MiB combined state together. With the Unix per-directory lock in `src/loop/session_state.rs` kept as submitted, all writers pass and the run state is stopped. With the lock line removed from `set_run_value`, the test fails with `blt-loop: No such file or directory (os error 2)`.

The round 01 fixes remain: test 1 orders the usage limit by a gate file, and test 2 fixes the code with the per-directory write lock. No Windows code changed.

## Changes

- `tests/cli.rs`: add `engine_state_write_race` (`tests/cli.rs:69730`) and call it at the start of `loop_engine_accepted_closed_repeat_runs_have_one_start_per_role` (`tests/cli.rs:69790`). Add `Supervised::command_at` (`tests/cli.rs:13027`) so the writers run a gate wrapper around the `blt-loop` binary.
- `src/loop/session_state.rs`: keep the submitted per-directory write lock unchanged (`lock_write_dir` at `:231`; `set_run_value` lock at `:874`).
- Round 01 changes remain in `src/loop/engine.rs`, `src/loop/session_state.rs` and test 1 in `tests/cli.rs`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: writers contend on the fixed temporary state paths | `tests/cli.rs:69730-69788` removes `roles`, writes a 4 MiB combined `run` file, starts 8 gated `session stop` processes, releases them together, and checks each exit and `state=stopped`. Case group: concurrent `set_run_value` writes to `run.loop-tmp` and `roles.loop-link`; the case is covered by the gated writers in `engine_state_write_race` (`tests/cli.rs:69790`). |
| D1: test passes with the submitted code | `cargo test --locked --test cli --quiet loop_engine_accepted_closed_repeat_runs_have_one_start_per_role`: 1 passed in 9.58s locally. On billet-mac, the same target test passed 3 in a row: 54.38s, 54.86s, 54.66s (log `tmp/remote/billet-mac-20261221-062819.log`). |
| D1: test fails with the lock-removal mutant | In a copy of the worktree, delete `let _lock = lock_write_dir(&self.dir)?;` from `src/loop/session_state.rs:874`, then run `cargo test --locked --test cli --quiet loop_engine_accepted_closed_repeat_runs_have_one_start_per_role`: failed 5 of 5 runs; first failure at `tests/cli.rs:69773`: `blt-loop: No such file or directory (os error 2)`. |
| Contract Change 1: cause of test 1 is in the test | `tests/cli.rs:71506` makes the agent wait for `$FAKE_DIR/identity-limit-open` before its usage limit; `tests/cli.rs:71536` writes the gate after `Changed:` sees the running line. No sleep sets the order; test 1 passed 3 in a row on billet-mac: 12.69s, 12.80s, 13.24s (log `tmp/remote/billet-mac-20261221-062819.log`). |
| Contract Change 1: cause of test 2 is in the code | `src/loop/session_state.rs:231-267,615-623,873-889` and `src/loop/engine.rs:326-331,446-454,1805-1809` serialize state writes with the per-directory lock, including all target directories in `publish_writes`. Test 2 passed 3 in a row on billet-mac (log above). |
| Contract Change 2: nothing Linux and Windows need changed | Linux full suite and clippy pass; Windows-target clippy pass (`x86_64-pc-windows-msvc`). Windows code is unchanged by the `#[cfg(unix)]` lock branch. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 + 80 + 887 (1 ignored) + 23 passed, 0 failed; no new test count.
- `cargo +1.89 test --locked --quiet`: exit 0; same counts, 0 failed.
- `git diff --check`: exit 0.
- `cargo test --locked --test cli --quiet loop_engine_accepted_closed_repeat_runs_have_one_start_per_role`: 1 passed in 9.58s.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b237
Branch: b237-make-two-cruise-tests-pass-on-macos
Fingerprint: HEAD f6f7383cf0295305d50595c9ecf36d80ac7021a8 diff 0110cf253dac untracked e69de29bb2d1
Change: 8b5bc058fc74d4534e604c74e05733b5715382d6
Change base: f6f7383cf0295305d50595c9ecf36d80ac7021a8
Change tree: 3ae5a7f49f5dcd967884333b2a93cdfa8ed81fb3
