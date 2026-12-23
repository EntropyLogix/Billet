# Audit: B291, round 02 (lead)

## Verdict

accepted

## Code state

`Code:` line: matches the handoff (HEAD c09255fe8d72 diff 7ef93081f146 untracked e69de29bb2d1). `git status --short` in the worktree: only `M tests/cli.rs`, before and after all probes. Mutants were made only in a copy (`/config/workspace/Billet/tmp/b291-r2`, own target dir), removed at the end.

## Findings

### lead-1 (P3) Handoff count for the old test with the 40 ms delay is not what I got

- Kind: normal use
- Where: `.blt/docs/50804ce00b/review/round-02/handoff.md`, Evidence, row "40 ms delay, old test (main)"
- Problem: the handoff says the old test fails 30 of 30 with the 40 ms delay. In my run it failed 17 of 30 and passed 13 of 30 (12 at "inbox --wait must not hold reader lock while polling", 5 at `writer_lock_retry.try_lock().is_ok()`). In round 01 I got 0 of 30 pass with the same change. The count depends on timing; the done point ("the old test fails often") still holds.
- Reproduce: in a copy, put `std::thread::sleep(Duration::from_millis(40));` before `drop(lock);` in `wait_unread` (`src/loop/navigate/channel.rs:1078`), use `tests/cli.rs` of HEAD (main), build `blt-loop` and the `cli` test, run `--exact loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` 30 times idle.
- Expected: no change to code. The handoff count is evidence of one run only; the done point is met.

## Verified claims

- Contract notes: the contract has no `Contract notes:` IDs; the handoff says none. Nothing to check.
- Previous decision D1 (lead-1 of round 01): done. `wait_lock_free_often` (`tests/cli.rs:14225`) takes 60 samples 7 ms apart and needs `free * 4 >= tries`; its 3 uses are as in round 01 (read the diff). The cause of round 01 lead-1 was a measure (a fixed count of free tries over up to 20 s) that the short gap between two reads reaches by chance. The new measure is a share of a fixed number of samples, so a longer run time under load does not give the fault more chances. Counts below, my runs, 30 runs each, load = 44 `sh -c 'while :; do :; done'` on 22 cores; each count is notes lock / reader lock / reader lock after race:
  - right program, idle: 30/30 pass; 60 / 58–60 / 58–60.
  - right program, load: 30/30 pass; 60 / 57–60 / 58–60.
  - M1, 40 ms delay before `drop(lock)`, idle: 30/30 pass; 60 / 30–35 / 30–33.
  - M1, load: 30/30 pass; 60 / 29–36 / 29–34.
  - M2, fault (`drop(lock)` after the 50 ms sleep), idle: 0/30 pass, all at "inbox --wait must not hold reader lock while polling: lock was free only 0|1|2 of 60 times".
  - M2, load: 0/30 pass, free 0 or 1 of 60.
  - Old test (HEAD) with M1, idle: 13/30 pass, 17/30 fail (lead-1).
  The limit 15 of 60 is between the fault's highest count (2) and the 40 ms delay's lowest (29), also under load. Handoff numbers for the new test confirmed.
- Same case group on this path (every use of the helper): the notes lock probe is 60/60 in all variants; the reader lock probe and the probe after the race use the same helper and the same measure. M2 is caught at the first reader lock probe, so the probe after the race is not checked by its own mutant; it uses the same code, and its counts with the right program and M1 are in the list above.
- Cases fixed in round 01 still hold: the listen sign waits (`wait_lock_held`, and the inline `wait_until` on `open_listen_lock`) are unchanged and use `wait_until` with `LONG_LIMIT` (120 s, `tests/cli.rs:14208`, `:14216`). The second listen wait is written inline, not with `wait_lock_held`; same behavior, not a finding.
- Time limit: the helper is bounded by 60 tries (about 0.5 s and more under load); D1 asked to keep a time limit, and a fixed number of tries is one.
- Item 4 (only tests): `git diff --stat` in the worktree: only `tests/cli.rs`.
- Gates, run by me in the worktree: `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; same with `--target x86_64-pc-windows-msvc` exit 0; `cargo test --locked` exit 0 (cli: 1050 passed, 1 ignored; others 14, 159, 23).
- Left-over processes: after the fault runs I stopped the `inbox --wait` processes of my copy (`pkill -f b291-r2/target/debug/blt-loop ...`). One process of another session (`/tmp/tmp.F4xLTiX60C/b247/...`) I did not touch.
- Mutants: M1 and M2 above (behavior of the lock probe, the point with the changed test). No mutant for items 2–4: item 2 was checked in round 01 and its code did not change; items 3 and 4 are about which tests change, checked by reading and `git diff`.

## Not verified

- Behavior on the real macOS runner: not run. A CI run on macOS with some reruns of this test would confirm it.
