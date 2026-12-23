# Audit: B291, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` line: matches the handoff (HEAD c09255fe8d72 diff ff13b5b77a6c untracked e69de29bb2d1). `git status --short` in the worktree: only `M tests/cli.rs`, also after all probes. Mutants were made only in a copy (`/config/workspace/Billet/tmp/b291-mut`, own target dir).

## Findings

### lead-1 (P2) The fault mutant passes the new test under CPU load

- Kind: rare system
- Where: `tests/cli.rs:14225` (`wait_lock_free_often`: needs 5 free tries, no other limit than 20 s)
- Problem: With the fault (reader lock kept while `wait_unread` sleeps), the lock is still free for a short moment between `drop(lock)` and the next `lock_read_at`. The helper counts free tries over up to 20 s (about 1000 tries), so by chance it gets some free tries also with the fault. Counts I saw with the fault: idle 0–3 (40 runs), 6 busy loops 0–4 (12 runs), 30 busy loops on 22 cores 2–4 and one run with 5 or more. Under the 30 busy loops the new test passed 1 of 10 runs with the fault. The margin between the fault and the limit of 5 is small, and a slower machine (the macOS runner) makes the gap longer. The done point "with a temporary fault ..., the new test fails" is not met under load.
- Reproduce: in a copy, move `drop(lock);` in `wait_unread` (`src/loop/navigate/channel.rs:1078`) to after `std::thread::sleep(Duration::from_millis(50));`; `cargo build --bin blt-loop`; start 30 `sh -c 'while :; do :; done'`; run the new test binary `--exact loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` 10 times. Result: 1 of 10 `test result: ok`; the other 9 fail with "lock was free only 2|3|4 times".
- Expected: the probe tells "lock taken only for reads" from "lock kept while sleeping" by a measure the fault cannot reach by chance (for example most tries free, not a fixed number of free tries in a long time). With the fault, the new test fails 30 of 30, also under the same load where the right program must pass. The right program still passes 30 of 30 idle, under load, and with the 40 ms delay.

## Verified claims

- Contract notes: the contract has no `Contract notes:` IDs; handoff says none. Nothing to check.
- Item 1 (probes repeat to a limit): read the diff; the notes lock probe, the reader lock probe and the old `writer_lock_retry` now call `wait_lock_free_often`. Mutants below.
- Item 2 (fixed sleeps): read the diff; the 200 ms and 150 ms sleeps before the waiters are replaced by a wait for the shared `<writer>.listen` lock. I read `begin_listen` and `listen_lock_at` (`src/loop/navigate/channel.rs:293`, `:1047`): the shared listen lock is taken before the poll loop, after `touch_seen_at`, so the sign also means the waiter no longer writes its state at start (this makes the test's direct write of `state_a` in the race part safe). The kept 200 ms sleep after `drop(cur_holder)` only backs a negative assert (`try_wait().is_none()`); a late waiter cannot make it fail, and the real check (no `stolen-by-reader` in the output) is later. Accepted.
- Item 3 (other tests): `grep -n try_lock tests/cli.rs` and the `--wait` tests. Other uses are in a `wait_until` loop, assert a lock the test holds itself, or are not channel/inbox. The single probe at `tests/cli.rs:86029` (`cruise.read.lock` in `loop_navigator_channel_output_does_not_block_and_warns_once`) is of a file no program code uses (`grep -rn "cruise.read" src`: no result), so it cannot fail by timing; not this case group. Other `--wait` tests wait for "listens now" with a limit. Claim confirmed.
- Item 4 (only tests): `git diff --stat`: only `tests/cli.rs`. Confirmed.
- Gates, run by me in the worktree: `cargo fmt --check` ok; `cargo clippy --locked --all-targets -- -D warnings` no output; same with `--target x86_64-pc-windows-msvc` no output; `cargo test --locked` exit 0 (cli: 1050 passed, 1 ignored).
- Mutants (copy, blt-loop binary rebuilt, test binaries of the old and the new test kept):
  - M1, item 1 / done point 1: `sleep(40 ms)` before `drop(lock)` in `wait_unread`. Old test 0/30 pass (fails at "inbox --wait must not hold reader lock while polling"), new test 30/30 pass. Handoff said old 9/30; here worse, same result.
  - M2, item 1 / done point 2: `drop(lock)` after the sleep. New test fails 40/40 idle and 12/12 with 6 busy loops, but passes 1/10 with 30 busy loops: lead-1.
  - M3, item 2: `sleep(400 ms)` in `wait_unread` before `begin_listen` (waiter starts late). New test 10/10 pass; old test also 10/10, so this mutant does not separate them, but the new test waits on the sign as asked.
  - Items 3 and 4: no mutant, they are about which tests change; checked by reading and `git diff`.
- Done point 3 (30 of 30 under load): right program, 30 busy loops on 22 cores: new test 30/30 (old test also 30/30). Confirmed.
- Cases:
  - files missing: checked by a probe — the test opens the `.listen` file with `create(true)` right after spawn, before the waiter makes it; all runs above pass, and the program opens the file with `create(true), truncate(false)`, so a file made by the test is fine. Unreadable, empty, not made by the tool: not used here, because the test only takes locks on files of its own temporary home.
  - a tool failing in the middle of a change: not used here, because the change only adds waits in a test; nothing is written.
  - parallel work: checked by a probe — the full suite and the mutant runs ran at the same time and under busy loops; the test uses its own HOME and state dir.
  - the repository (submodules, nested checkouts, renames, long histories): not used here, because no git logic changes.
  - the system: another OS — the helpers are `#[cfg(unix)]`, Rust `try_lock` is `flock` on Linux and macOS; Windows cross clippy passes. Long paths and case-insensitive file systems: not used here, because no path logic changes.
  - a run stopped in the middle: checked by a probe — when a probe fails, the `inbox --wait` child keeps running after the test ends (about 30 such processes after the failing runs, which I stopped). The old test does the same on its asserts, so this is not a regression of this change.

## Not verified

- Behavior on the real macOS runner: not run. A CI run on macOS (some reruns of the test) would confirm the pass side.
