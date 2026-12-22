# Audit: B272, round 03 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B272`: `Code: matches the handoff (HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff 1930ea13245b untracked e69de29bb2d1)`; `blt-loop status B272` at the end of the audit: the same. I read the diff against `ea660dd` (the merge base with `main`) in `/config/workspace/Billet-b272`. Probes ran in a copy in `/config/workspace/Billet/tmp/b272-r3-lead/repo`, mutants in four copies `m1`..`m4` next to it (deleted at the end). Note: a copy of `target/` keeps the old `CARGO_BIN_EXE_*` path, so the first mutant run tested the worktree binary; I touched `tests/*.rs` and `src/*.rs`, checked with `strings` that each test binary names the copy's `blt-loop`, and ran all mutants again. Only the second run is used below. The probes used the worktree binary, which is the same code.

## Findings

### lead-1 (P3) No test shows that the number of `--wake N` sets the time of the wake

- Kind: normal use
- Where: `src/loop/cruise.rs` `wait_mode` (`Wake::Minutes(minutes) => (Some(wake_duration(minutes)), ...)`); tests `wake_minutes_are_read_as_minutes_without_the_test_override`, `wake_defaults_to_fifty_minutes_and_off_never_wakes`, `loop_cruise_wake_returns_one_line_and_other_steps_come_once_at_the_next_return`.
- Problem: the unit test checks `wake_duration(2)` and the default (`wake: None` gives 3000 s), and the CLI test with `--wake 7` checks only the `Next:` text, with `BLT_LOOP_TEST_WAKE_SECONDS` set. No test checks that `--wake N` gives a wait of N minutes. The code is right by reading. The contract asks that tests cover `--wake` with a number; a test with a number is there, but not for its time.
- Reproduce: mutant in a copy: `Wake::Minutes(minutes) => (Some(wake_duration(DEFAULT_WAKE_MINUTES)), minutes.to_string())` (every number waits 50 minutes). `cargo test --locked -q wake`: all pass (unit: 2 passed; cli: 9 passed).
- Expected: a test fails for this mutant, for example `wait_mode` with `wake: Some(Wake::Minutes(7))` gives `after == Some(420 s)`.

### lead-2 (P3) A new run that starts while a wait writes its return prints the same steps again

- Kind: rare system
- Where: `src/loop/cruise.rs` `attempt` (`lock_cruise_end_for_replace`, then `engine::cruise_end_with_lock`, which passes no read lock: `cruise_end_locked(..., None)`), against `engine::print_peeked_in_run` (moves the offset only after the write).
- Problem: `print_peeked_in_run` checks the offset, lets the end lock go, writes, then moves the offset. The old-end print at the start of a new run takes the end lock but not `read.guard`, so it can read from the old offset while a wait is in its write. Both print the same steps. Case group (readers that take events without `read.guard`): only this path; `consume_in_run`, `take_cruise_end` and `print_peeked_in_run` take it.
- Reproduce: probe test in the copy: `held_run`; second issue prepared; `--wait --wake off` with a pipe nobody reads; 1500 filler lines and a usage limit line; open the gate; wait for `cruise/end`; spawn `navigate cruise B2` and read its output in a thread; after 6 s read the waiter. Output: `queue after 6 s: "B2\n"`, `waiter has filler: 1, new run has filler: 1, waiter line1: Some("Reason: usage limit"), new run limit lines: 1`. Without a slow pipe the window is the time of one write.
- Expected: each step is printed once, also when a new run starts while a wait writes (for example the old-end print waits for `read.guard`, or skips what a wait is printing).

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --all -- --check`: 0. `cargo clippy --locked --all-targets -- -D warnings`: 0. `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: 0. `cargo test --locked`: 14, 101, 999 (1 ignored), 23 passed, 0 failed.
- Round 02 decision:
  - D1: read the code: `print_peeked_in_run` takes `read.guard`, checks end and offset under end lock and `events.guard`, lets both go, writes, takes both again to move the offset. The engine (`append_events`) takes only `events.guard`. Lock order read → end → events in `consume_in_run`, `take_cruise_end`, `print_peeked_in_run`; no path takes `read.guard` after the end lock. `loop_cruise_wait_with_a_pipe_nobody_reads_does_not_stop_the_issue` passes; it waits for `cruise/end` before it reads the pipe, and counts filler lines across both returns. I did not run the developer's mutant again (lock held during the write); my probe below shows the run goes on with an unread pipe.
  - D2: `stopped_state` keeps a `SessionState` per ID (`KnownStates`); `SessionState` holds only paths, so `settled_stop` and `run_state` still read the state files at each check: no old state. Mutant `stopped_state(..., &mut KnownStates::new())`: `loop_cruise_wait_without_a_stop_calls_blt_only_a_few_times` fails. Caught.
  - D3: `read_ended_run` sends a `--wait` to `wait_end_return`; the old-end print uses `return_reasons`. Tests check line 1 `Reason: closed, end` (assertions read). Mutant: no `end` in `return_reasons`: both tests fail. Caught.
- Navigator note (1) of round 03, long wait with a stop printed (probes, two issues: B1 stopped, B2 held by a gate, then a `--wait --wake off`):
  - answered by hand (`blt-loop answer B1 rework`): still waiting after 3 s; then B2 taken out: `Reason: closed, end`, `Run ended: 2 issues: 1 closed, 1 stopped`; no `Waiting for an answer: B1`. Right.
  - added during the wait (`navigate cruise B3`): still waiting after 3 s; then B2 taken out: `Reason: closed`. No wrong stop.
  - taken out (B2 by `navigate cruise stop B2`, B1 still stopped): returns with `Reason: stop` (in the closed-by-hand probe) or a later reason. No stop missed.
  - closed by hand (`blt close B1` while its stop waits): still waiting while B2 can move; then B2 taken out: `Reason: stop`, `Waiting for an answer: B1`. Plain `navigate cruise` after it also prints `Next: answer each stop above`: the stop file stays, the engine still waits for the answer, so the wait says the same as plain cruise. Not a wrong stop.
- Full round cases:
  - files: checked by a probe: `events.offset` with garbage (wake, no crash; events read from the start as plain cruise does), offset past the end (next reason returns with all events), `events` deleted (wake, no crash). Unreadable `read.guard`: not used here, because it is made by the tool next to `events.guard` and fails the same way.
  - a write failing in the middle: `loop_cruise_wait_with_a_closed_stdout_loses_no_stop` passes; by reading, `write_cruise_end_output(...)?` returns before `write_offset`.
  - parallel work: checked by probes: waiter with an unread pipe plus plain `navigate cruise` (blocked until the pipe is read, then each step once: waiter filler 1, plain 0), plus `navigate cruise B3` (added to the queue at once, its wait blocks until the pipe is read, then filler 0), plus a new run (lead-2). Two waiters: union and two-wait tests pass.
  - the repository (submodules, nested checkouts, renames, long histories): not used here, because the new code runs no git and keys its state by the root hash, as before.
  - the system: Windows clippy clean; the wait tests are `cfg(unix)`, so Windows behavior is not tested (see Not verified). Letter case: `read.guard` and `events.guard` differ in more than case. Long paths: no new path depth.
  - a run started again or stopped in the middle: `File::lock` locks go when the process dies; `loop_cruise_wait_starts_a_dead_driver_again_and_the_run_goes_on_without_a_wake` passes; a wait takes nothing before it prints (D1 of round 01).
- Mutants (second run, product code only, each in a copy; "caught" = at least one listed test failed):
  - reason usage limit (dropped from `due`): `..._returns_for_a_usage_limit` fails. Caught.
  - reason message (`has_msg` dropped): `..._returns_for_a_message_in_the_channel` fails. Caught.
  - reason stop (`has_stop_line` dropped): `..._goes_on_while_another_issue_moves_...` fails (the one-issue stop test passes, because the D3 check also returns). Caught.
  - reason closed (`closed_ids` branch off): `..._returns_closed_when_one_issue_closes_and_the_other_runs` fails. Caught.
  - reason reset or peak hours: not made again; round 02 mutant caught only at the 50 minute wake (rejected point of round 02).
  - other steps end the wait (`|| !events.is_empty()` in `due`): union test fails. Caught.
  - printed once (no `write_offset` after the write): stop test and union test fail. Caught.
  - two waits (no offset check before the write): union test and `..._second_waiter_keeps_waiting_...` fail. Caught.
  - `--wake` default 50 → 60: `loop_cruise_wake_defaults_to_fifty_minutes` fails. Caught.
  - `--wake off` waits 50 minutes: `loop_cruise_wake_off_and_the_wait_variable_do_not_end_a_wait` fails. Caught.
  - `--wake N` uses 50: not caught (lead-1).
  - bad value (leading `0` allowed): `loop_cruise_refuses_a_bad_wake_and_wake_without_wait` fails. Caught.
  - `--wake` without `--wait` allowed: same test fails. Caught.
  - plain cruise unchanged (`wait_mode` without the `!options.wait` check): `loop_cruise_without_wait_keeps_the_wait_variable` fails. Caught.
  - `BLT_LOOP_WAIT` ends a `--wait`: `loop_cruise_wake_off_and_the_wait_variable_do_not_end_a_wait` fails. Caught.
  - D3 stop with no issue that can move (check off): `..._returns_at_once_for_a_stop_that_was_printed_and_not_answered` fails. Caught.
  - Points without mutants: help, README, role text, snapshots (text; `loop_prompts` 23 passed).
- Documents: `README.md` says `BLT_LOOP_WAIT` is for cruise without `--wait` and `--wake` for `--wait`; `loop/README.md`, `loop/roles/navigator.md` (background, no poll, `--wake` below the cache time), help and usage match the behavior. Basic English: checked, no finding.
- Contract notes: the header has no `Contract notes:` line; the handoff says none. No finding.
- A wait with an unread pipe blocks the other readers (plain cruise, the wait of `navigate cruise ID`, other waits, the end take) until the pipe is read, because they take `read.guard`. This is the design of the navigator note of round 02 for D1; the engine and the queue are not blocked. No finding.

## Not verified

- Windows behavior of `--wait` and `read.guard`: the cruise tests are `cfg(unix)`; only the Windows clippy gate ran. A run of the wait tests on Windows would confirm it.
- The developer's D1 mutant (locks held during the write) was not run again by me; my unread-pipe probes of the current code confirm the fixed behavior only.
