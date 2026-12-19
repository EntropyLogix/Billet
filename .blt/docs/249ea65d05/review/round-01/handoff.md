# Handoff: B200, round 01

## Summary

`receive` is not slow in the product and it does not wait for state that never comes. The receive test fixture showed the old pull request head on the first read after a push and updated it only after that read. Thus `wait_own_pushed_head` slept one fixed second after each push. The fixture now syncs the pull request state after a successful push, so `receive` sees the new head on its first read. All test limits with the same 30 second value now use a 120 second hang limit.

## Changes

- `tests/cli.rs`: in `RECEIVE_GIT`, after a successful `git push`, run `$GH_DIR/mutate` once to update the pull request head, base, runs and pull request list, as GitHub does when a branch moves. `RECEIVE_GIT_SYNCED` stops a nested sync from a push inside the sync script.
- `tests/cli.rs:447`: `RECEIVE_TEST_LIMIT` changes from 30 to 120 seconds. The `receive` helper and the direct `output_with_limit` uses of this limit share it.
- `tests/cli.rs:14058`: `wait_for_events` uses `LONG_LIMIT` (120 seconds) instead of 30 seconds.
- `tests/loop_prompts.rs:155`: `RECEIVE_TEST_LIMIT` changes from 30 to 120 seconds. `exec_call` uses it for every prompt snapshot call.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Find if `receive` waits or is slow | Before the change, `strace -f -e trace=clock_nanosleep` on `loop_contribute_again_accepts_a_candidate_pushed_by_receive` showed 80 sleeps of 50 ms: four 1 second blocks, one after each of the four pushes. A receive call took about 2.0 seconds and the test took 12.11 seconds. The cause was `RECEIVE_GH` running `mutate` after it served `pr-*.json`, so `wait_own_pushed_head` (`src/loop/receive/take.rs:853`) got the old head first and slept until its next poll. No other long sleep was present. |
| Fix cause: wait for a state, not a fixed time | `RECEIVE_GIT` (`tests/cli.rs:42701`) now calls `mutate` after a successful push. After this change, the same strace command showed 0 sleeps of 40 ms or more. `cargo test --locked --test cli loop_contribute_again_accepts_a_candidate_pushed_by_receive --quiet` passed in 8.10 seconds (8.00 seconds on a later direct binary run). |
| Check the other tests that use the same 30 second limit | `grep -rn "from_secs(30)" tests src` found only `tests/cli.rs:447`, `tests/cli.rs:14058` and `tests/loop_prompts.rs:155` before the change; all three now use 120 seconds. After the change the grep finds no match. |
| 200 runs while 4 full suites run | 200 runs of `loop_contribute_again_accepts_a_candidate_pushed_by_receive`, 44 at a time, while 4 full `cli` suites ran in a loop: 200 of 200 exited 0. The longest test run took 66 seconds. The highest load average was 143.96 on 22 CPUs. In those 4 suites every `loop_receive*` and `loop_contribute_again*` test passed; the only failure was the existing B207 test `loop_engine_session_limit_again_clears_used_marks` in 3 of the 4 suites. |
| Contract scope | Only test files changed: `tests/cli.rs` and `tests/loop_prompts.rs`. |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --all -- --check`: passes.
- `cargo clippy --locked --all-targets -- -D warnings`: passes.
- `cargo test --locked --quiet`: passes (14, 83, 802 with 1 ignored, and 23 tests).
- `cargo +1.89 test --locked --quiet`: passes (same counts).
- Load run: 200 of 200 target runs passed while 4 full `cli` suites ran at the same time.

## Disputed

None.

## Unrelated problems recorded

- In the load run, 3 of the 4 full suites failed only `loop_engine_session_limit_again_clears_used_marks`. This is the open issue B207. No new issue was added.

Worktree: /config/workspace/Billet-b200
Branch: b200-make-the-contribute-and-receive-test-stable-under-load
Fingerprint: HEAD aa4c1fb06a51c2f858bf8af47009979ca021299c diff 42f13e38d1c8 untracked e69de29bb2d1
Change: c53b2094e88d4f9ada7c4c52eeef0adb644384a0
Change base: aa4c1fb06a51c2f858bf8af47009979ca021299c
Change tree: 954571eb5c268ccc4b4c4cc79c4ca4c63ab6533d
