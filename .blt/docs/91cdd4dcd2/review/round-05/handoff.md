# Handoff: B226, round 05

## Summary

The branch is rebased on `main` with B228. It keeps the run ID, end lock
and signals of B228 and the agent choices of B226. D1 to D3 are fixed.
A command keeps the run ID it planned with and plans again when the run
changes. The driver reads the current state of every queued ID before it
writes `end`. Reads and cleanup of an ended run go through the shared
`take_cruise_end` and `finish_cruise_end` path. Lock and guard files of a
cruise run are outside the removable `cruise` directory. Proposals lead-4
to lead-7 are all done.

## Changes

- `src/loop/cruise.rs`: a new run uses `new_run_id` (the same occurrence
  source as B228 stop occurrences) and writes `run-id` in the same staged
  publish as the queue, settings and issue state. `running_run` keeps the
  planned run ID. It reads the queue and settings through `in_run`, and
  checks the same ID, live settings and no `end` again under the end and
  queue locks just before publish. A mismatch returns the internal retry;
  `attempt` plans again from the top, five times at most. The run ID goes
  into the issue state of a live add. New-start publishing keeps both the
  old events and the B228 stop and end signals.
- `src/loop/engine.rs`: `CruisePaths` now places `driver.lock`,
  `queue.guard`, `events.guard` and `stop-shown.guard` next to the cruise
  directory, not inside it. Cruise event append, peek and consume use the
  outside events guard. `record_shown` uses the outside stop-shown guard;
  the new-start aside path uses the same guard. `in_live_cruise_run` reads
  the issue's run ID and checks the same live run and queue membership in
  `in_run`. `remove_from_cruise_queue` takes the caller's run ID and does
  its last queue read and write in one queue lock inside `in_run`.
- `src/loop/engine/driver.rs`: before writing `end`, `finish_cruise`
  reloads every ID still in the queue and does not end when one is not
  terminal. When a completed role is no longer in the issue's table, the
  driver marks it done before the failure and retry logic.
- `src/loop/answer.rs`, `src/loop/session.rs` and
  `src/loop/engine/driver.rs`: the answer path uses `in_live_cruise_run`
  and passes a run ID to the cruise driver start. Cruise stops pass the
  run ID stored in the issue state to `remove_from_cruise_queue`.
- `src/loop/work.rs` (lead-6): attach accepts a readable roles source;
  `roles_bytes` reads the combined `run` file first, so a missing `roles`
  link does not start a new run.
- `src/loop/session_state.rs` (lead-7): a symlink staging error goes to
  the shared staging-error path, so earlier temporary files are removed.
- `tests/cli.rs`: new or changed race tests for D1, D2, lead-4, lead-5
  and lead-6. `src/loop/engine.rs` and `src/loop/session_state.rs` have
  unit tests for same-second run IDs and lead-7.
- Rebase conflict results: the prompt snapshots now include the closer
  `Commit:` and `Not committed:` lines from B228 and the `--role` forms of
  B226. No second run-identity mechanism was added.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Rebase: B228 signals still work | `tests/cli.rs:22640` `loop_engine_cruise_signals_a_new_stop_and_the_end`, `tests/cli.rs:23421` `loop_cruise_restart_collects_new_stops_in_one_signal` (old unread stop plus new stop: exactly two bells), and `tests/cli.rs:23262` `loop_cruise_end_retry_and_second_reader` passed in the clean full suites. |
| Rebase: B226 choices still work | `tests/cli.rs:70459` `loop_cruise_gate_off_while_running_and_gate_on_without_profile_gate`, `tests/cli.rs:70561` `loop_cruise_choice_restart_and_leave_run`, and the named-agent and `--role` tests around them passed in both clean full suites. |
| D1: a waiting add uses the run that takes it | `tests/cli.rs:72158` `loop_cruise_waiting_add_uses_the_run_that_is_live`: the add of B2 is held on its issue lock after loading the ID; the last issue of the old run stops, the run ends, and a replacement run starts with default profile `two` (Codex). After the lock is free, the command prints `Added: B2`; B2's `run` has the replacement `run-id`, its table has `dev codex m-b`, the second dev starts in Codex, and no `dev claude B2` call exists. Code: `cruise.rs:724` and the pre-publish check at `cruise.rs:1100`; `engine.rs:118`. |
| D1: runs started in the same second | `src/loop/engine.rs:2206` `run_ids_are_unique_in_the_same_second` loops until two generated IDs are in the same second and asserts that both the IDs and sequence parts differ. |
| D1 mutant | In `lock_run`, replacing the ID comparison with only `paths.dir.is_dir()` makes `cargo test --locked --quiet --test cli loop_cruise_waiting_add_uses_the_run_that_is_live` fail with exit 101 in 3.97 seconds: the `run-id` assertion for B2 fails. |
| D2: finish reads current state | `tests/cli.rs:72241` `loop_cruise_finish_rereads_a_queued_issue_state`: the driver is paused before its final queue check after B1 is stopped. A real `navigate cruise B1` command prints `Added: B1` in the still live run. After the gate opens, `dev claude B1` starts a second time and `end` does not exist. This uses the saved default because no new choice was given. Code: `driver.rs:301`, especially the reload loop at `driver.rs:314`. |
| D2 mutant | Removing the `for id in &queue` reload loop from `finish_cruise` makes `cargo test --locked --quiet --test cli loop_cruise_finish_rereads_a_queued_issue_state` fail with exit 101 after 128 seconds at `finish recheck issue starts again`: the added-back issue does not start. |
| D3: old readers cannot take a new run | `tests/cli.rs:23029` `loop_cruise_old_end_reader_keeps_a_new_run` pauses an old cruise or session reader before the end lock, consumes the old end through another reader, makes a new ended run, and then lets the old reader finish. The old reader prints only `Next: none`, gives no bell, and the new end stays until its own reader consumes it. `tests/cli.rs:23106` checks that `session wait` for an old issue does not print or remove a new run. `tests/cli.rs:23168` checks a caller that started waiting before the end. Code: `engine.rs:1310` and `engine.rs:1350`. |
| D3: lock files stay in place | `tests/cli.rs:23262` `loop_cruise_end_retry_and_second_reader` covers offset retry after a failed write, a reader killed while it waits for the events guard, and a second reader. After cleanup `cruise.queue.guard` and `cruise.events.guard` still exist outside the removed directory. |
| D3 mutants | The same ID-comparison mutant as D1 makes `cargo test --locked --quiet --test cli loop_cruise_old_end_reader_keeps_a_new_run` fail with exit 101 in 0.29 seconds: the old reader wrongly gives a bell for the new run. Moving the driver, queue, events and stop-shown guard paths back inside `cruise/` makes `cargo test --locked --quiet --test cli loop_cruise_end_retry_and_second_reader` fail with exit 101 in 0.20 seconds: `cruise.queue.guard removed`. |
| Round-06 B228 places named in feedback-5 | `answer.rs:20` now uses `in_live_cruise_run`, and `answer.rs:317` passes a run ID to the cruise driver start. `engine.rs:1790` checks the issue's own run ID through `in_run` before reading the queue. `engine.rs:1811` takes the caller's run ID and reads and writes the queue in one locked `in_run` section. `tests/cli.rs:23542` `loop_cruise_stop_overlap_keeps_both_removals` covers overlapping queue removals. Inspection result: these three places now use the run ID and locks; no further change was needed. |
| lead-4: error after a role is taken out | Done. `tests/cli.rs:70459` uses `CRUISE_FAIL_ONCE=gate:claude`: the running gate leaves the choice with `--role gate=none` and then exits 1. The gate starts only once, the lead starts, and the events have no `retry after exit code` and no `failed`. Mutant: removing the `!role_present` block at `driver.rs:898` makes the test fail with exit 101 in 2.47 seconds; the events contain `gate ... retry after exit code 1`. |
| lead-5: choice reset in a live run | Done. `tests/cli.rs:70561` keeps B2 live, stops only B1, and adds B1 back with no option while the run stays live. The row is `dev ... running (claude)` and `roles` has no `# choice`. Mutant: seeding the add from the old state choice makes the test fail with exit 101 in 5.72 seconds; the table correctly has Claude but still has `# choice role dev b`. |
| lead-6: work attach uses the combined file | Done. `work.rs:323` uses `roles_bytes().is_ok()`. `tests/cli.rs:20203` `loop_work_attach_uses_the_combined_run_without_the_roles_link` removes the `roles` link after a run with `--role dev=b`; the next `work --role dev=a` attaches, says that the run keeps its choice, and the combined `run` still has `dev codex m-b`. Mutant: restoring the old `roles_file.is_file()` check makes the test fail with exit 101; the output starts `Run: new` and applies `dev=a`. |
| lead-7: refused link staging cleans up | Done. `session_state.rs:587` combines the remove and symlink errors into the normal staging result. `src/loop/session_state.rs:1203` `failed_link_stage_removes_the_earlier_temp_file` puts a directory at the link temp path; publishing fails and the earlier `run.loop-tmp` is gone. Mutant: changing the combination to an early `removed?` return makes the unit test fail with exit 101: `assertion failed: !first_temp.exists()`. |
| Every `Done when` of round 05 | The tests named above cover the rebase behavior, D1 including same-second IDs, D2 with a real live add-back and the saved default, D3 including a caller waiting before the end, the three named B228 places, and the README gates below. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --offline --all-targets --quiet -- -D warnings`: exit 0.
- `cargo clippy --locked --offline --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0.
- `git diff --check`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 + 78 + 869 (1 ignored) + 23 passed, 0 failed.
- `cargo +1.89 test --locked --quiet`: exit 0; the same counts, 0 failed.
- `loop_cruise_peak_hours_close_wait_releases_the_close_lock` crossed the
  test harness 60-second notice in both clean full runs, and passed both
  times.
- One earlier full run, while a second cargo build ran at the same time,
  had `loop_review_loop`, `loop_sessions_run_opencode` and
  `loop_modes_same_steps_and_stops` fail with empty stderr. Each passed
  alone. The two clean full runs above passed. The cause was not proved.

## Disputed

None.

## Unrelated problems recorded

None added. The possible flaky failures named under `Checks run` are not
part of this change and were not investigated further.

Worktree: /config/workspace/Billet-b226
Branch: b226-choose-agents-for-each-issue-in-cruise-named-agents-and-role
Fingerprint: HEAD 37317ee2f9d2db971b4952f57056a8f1b8bcf3c4 diff b0d5a2001b2c untracked e69de29bb2d1
