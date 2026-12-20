# Audit: B226, round 05 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `37317ee2f9d2db971b4952f57056a8f1b8bcf3c4`,
diff `b0d5a2001b2c`, untracked `e69de29bb2d1`. No contract notes.
Used the round 05 handoff and no other auditor report.

## Findings

### lead-1 (P1) A replacement can lose the previous run's unread end

- Kind: normal use
- Where: `src/loop/cruise.rs:1648-1687`,
  `src/loop/session_state.rs:546-550,623-632`.
- Problem: The start takes the old `end`, `events`, offset and shown
  stops out of the live paths. It reads and removes them by fixed
  `.loop-old` names after releasing the end lock. It does not use
  `take_cruise_end` and `finish_cruise_end`. A later start can replace
  those files. If output fails, the old events are not in a place
  that a cruise reader will read.
- Reproduce: End B3 without reading its end. Pause
  `navigate cruise B4` before line 1665 with GDB. Run
  `navigate cruise stop B4`, then `navigate cruise B5`. Resume the
  paused start. B5's start prints B4's end. B4's start exits 0 but
  omits B3's `Run ended:` and issue row. Second case: with B1 ended,
  send `navigate cruise B2` output to `/dev/full`. The start exits 2
  with B2 in the new queue. Later reads show only B2; the old end
  stays hidden as `end.loop-old` until B2's end is removed.
- Expected: Round 04 D3 and `feedback-5.md`: read and remove only the
  right run's end through the shared path. Each unread end prints
  once, and failed output leaves that end available for retry.

### lead-2 (P1) An old no-ID reader can take a new end

- Kind: normal use
- Where: `src/loop/cruise.rs:470-487,1354-1357`.
- Problem: The no-ID branch sees `end` before it reads the run ID.
  If the run changes in between, the shared helper checks the new
  ID. This gap is also in `main`; it is part of round 04 D3.
- Reproduce: End B6. Pause `navigate cruise` at line 1356 after the
  end check. In another call, read B6's end; start and stop B7.
  Resume the first reader. It prints B7's end and removes the new
  run. `loop_cruise_old_end_reader_keeps_a_new_run` pauses later,
  after the ID read, so it does not catch this case.
- Expected: The old reader prints only `Next: none` with no signal.
  B7's end stays for B7's reader.

### lead-3 (P2) An add can refuse on defaults from two runs

- Kind: normal use
- Where: `src/loop/cruise.rs:549-583,771-786,832-850`.
- Problem: The add reads settings under the end lock but reads the
  saved role table after it drops the lock. A refusal can return
  before the final run ID check. It can report a bad table or a
  missing default when the current run has no default by design or
  has a valid default.
- Reproduce: Pause an add at line 783 after reading the old settings.
  Replace the run. When the old run has a default and the replacement
  has none, the held add says `the saved default roles of the run
  are not valid`; an add to the replacement lists `profiles: one,
  two`. In the reverse case, the held add says `no default profile`
  although the replacement has profile `two` and the same add works
  on retry. Both held adds made no write.
- Expected: Round 04 D1 and points 7 and 17: use the settings and
  saved roles from the same run. Replan for the run that takes the
  issue or refuse that the run changed, without writing.

### lead-4 (P2) An old answer can start a new run's driver

- Kind: normal use
- Where: `src/loop/answer.rs:306-317`.
- Problem: After the issue lock is dropped, the driver start reads
  the current project run ID, not the answered issue's run ID.
  This is a proposal: the same read is in `main` and the answer path
  is outside round 04 D1 to D3.
- Reproduce: Answer `again` on stopped-for-answer B8. Pause at line
  316. Stop B8 and read its end. Start B9 with `BLT_LOOP_INTERNAL=1`
  so it has no driver. Resume the answer. B9 gets a `driver.pid`
  and starts running.
- Expected: The answer can restart only the driver of the run whose
  issue it answered.

## Verified claims

- Round 04 D1, final check: with GDB at `cruise.rs:1100`, replace
  the run just before the held add saves. B11 joined the new queue
  with the new run ID, `profile=two`, model `m-two`, `limit=7`,
  `audits=7` and `sessions={"claude":2}`. `tests/cli.rs:72215-72235`
  checks the earlier race at the issue lock. The settings and table
  read still have the gap in lead-3.
- Round 04 D2: `tests/cli.rs:72264-72284` adds the same ID back at
  the finish gate and checks the next dev start and no `end`.
  `src/loop/engine/driver.rs:303-326` checks the live queue and issue
  states before writing `end`.
- Round 04 D3: `tests/cli.rs:23056-23099,23168-23257,23262-23414`
  check a second reader, a waiter already in the old run, an offset
  failure and retry, and a guard held during cleanup. A reader with
  the old ID does not take the new run. The guard files are outside
  `cruise`. The two gaps above are not in those tests.
- B228: `tests/cli.rs:22662-22694,23461-23464` check the stop and
  end bells, notice text, no repeat, and an unread end on a new start.
  `tests/cli.rs:23542-23602` leaves the third ID after two queue
  removals overlap. `engine.rs:1790-1832` checks live membership and
  guards the queue read and write for one run. The answer still has
  the later driver-start gap in lead-4.
- Round 04 proposals lead-4 to lead-7: checked retry of a removed
  gate, choice reset on a live add-back, attach with no `roles`
  link, and cleanup after a link staging error. See
  `tests/cli.rs:70459-70624,20203-20228` and
  `src/loop/session_state.rs:1203-1227`.
- Gates passed on the handoff: `git diff --check`,
  `cargo fmt --all -- --check`, native and Windows
  `cargo clippy --locked --offline --all-targets --quiet -- -D warnings`
  (Windows with `--target x86_64-pc-windows-msvc`), and full
  `cargo test --locked --offline --quiet` on stable and 1.89.
- Mutants in a separate copy: all six runs failed on test assertions
  (exit 101). Comparing only the presence of a run ID broke the
  waiting add and the old end reader (`tests/cli.rs:72219,23078`).
  IDs based on seconds alone failed `engine.rs:2217`. Moving the
  queue and events guards inside `cruise` failed `tests/cli.rs:23295`.
  Dropping the end signal from a new start failed `tests/cli.rs:23464`
  (one bell, not two). Reversing the finish recheck failed
  `loop_cruise_finish_rereads_a_queued_issue_state` (no second dev).
  No mutant for document text or old proposal fixes outside this
  round's main checks; the named tests for those fixes passed.
- Files: checked by a probe. `tests/cli.rs:72353-72416` tries a
  missing, empty, wrong or not readable as a file saved role table.
  No failed add changes the queue. The replacement race also tests
  a table that is absent by design.
- A failure in the middle of a change: checked by a probe.
  Output to `/dev/full` gives lead-1. The staging fault in
  `tests/cli.rs:71958-72034` leaves the prior settings, queue and
  unread events in place.
- Parallel work: checked by a probe for overlapping adds, stops and
  readers. Changes on `main` are not used here, because these checks
  use run state after the rebase, not new commits on `main`.
- Repository forms: linked worktrees are in the add and restart
  tests. Submodules, nested checkouts, renames and long history are
  not used here, because reading or removing an end does not walk
  the source tree or git history.
- System: not used here beyond Linux and Git 2.43, because these
  probes use the Linux locks and signals. Windows compiles; no live
  test on Windows, other git versions, long paths or a file system
  that ignores case.
- Restart and stop: checked by a probe. Replaced old runs while
  readers and adds waited. `tests/cli.rs:70561-70624` also kills and
  restarts the engine, then adds back an issue that left a live run.

## Not verified

- No new audit of contract points already passed in round 04, as
  `feedback-5.md` directs.
