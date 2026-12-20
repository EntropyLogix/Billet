# Audit: B228, round 06 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ce893c41d7b1149b653b9559d1f1359c200cfb27`, diff `870ff517d5a9`, untracked `e69de29bb2d1`. I read the diff from the merge base, the contract, `feedback-5.md`, and the round 05 decision. No contract notes are open. Git status in the issue worktree did not change.

## Findings

### lead-1 (P1) An old cruise reader can start the driver of its replacement

- Kind: normal use
- Where: `src/loop/cruise.rs:508,609,793,993-999`; `src/loop/engine.rs:1450-1475,1503-1509,1953-1955`.
- Problem: The driver start does not get the run ID from its caller. Its lock is inside the run directory. It can still hold the old lock after the directory is removed, but checks the end and reads and writes the PID at paths in the new run. This path is not protected by the lock and ID check in the handoff.
- Reproduce: Start a cruise for proposed B1. Hold its `driver.lock` with `flock` and start a second `navigate cruise`; confirm it is waiting on that lock. In other calls, stop B1, read the end, and start a cruise for proposed B2 with `BLT_LOOP_INTERNAL=1` to leave it without a driver. Release the old lock. In the probe the old call printed `Next: none` with no bell, but wrote B2's `driver.pid`; its driver made B2's stop. No product code changed. This tests the attach path; the start, stop and issue wait paths also call the same helper without a run ID.
- Expected: A reader of an old run cannot start a driver for a new run or touch its driver files. It prints what it already has and `Next: none`, with no signal.

### lead-2 (P1) A cruise stop can put a stopped issue back in the queue

- Kind: normal use
- Where: `src/loop/cruise.rs:163-165,969-977`; `src/loop/engine.rs:1671-1684`; `src/loop/session.rs:1897-1899`.
- Problem: Before the change the stop path read and wrote the queue under one queue lock. It now drops that lock after the read and takes it again for the write. The outer end lock does not stop `session stop` from changing the queue in between. The second write then restores the removed issue.
- Reproduce: Start a cruise with B1, B2 and B3. Delay `navigate cruise stop B1` at the last `flock` on `queue.guard` with `strace`, after its final queue read and before its write. Run `session stop B2`. Both stop calls succeed. The queue is `B1,B3` just after `session stop B2`, then `B2,B3` after `navigate cruise stop B1` ends.
- Expected: Both removals stand; the queue has only B3.

### lead-3 (P1) Proposal: an end read drops the report when events cannot be read

- Kind: forced failure
- Where: `src/loop/engine.rs:1220-1224,1255-1257`.
- Problem: An event read failure counts as an empty file. The command can signal an end and remove the run without printing its report. This is round 04 lead-2, not a new fault.
- Reproduce: End a cruise, then move `events` aside or make it unreadable. In both probes `navigate cruise` exited 0, printed only `Next: none`, rang once and removed the run.
- Expected: Report the read error, keep the end for retry, and do not signal for an end that was not printed.

## Verified claims

- Round 05 D1: `loop_old_live_reader_keeps_a_new_cruise_run` passed for both readers (`tests/cli.rs:23137-23227`). The paused reader prints only `Next: none`, gives no bell and leaves the shared cruise offset unchanged. A reader of the new run prints its stop and rings once. The test fails with a bell in the old issue wait when the lock no longer checks the ID. The event read fault in D1 is fixed; the driver path still has the same class of fault (lead-1).
- Earlier fixes: `loop_cruise_old_end_reader_keeps_a_new_run`, `loop_session_wait_keeps_its_own_cruise_run`, `loop_cruise_end_retry_and_second_reader`, and `loop_cruise_restart_collects_new_stops_in_one_signal` passed (`tests/cli.rs:22998,23075,23231,23387`). Their assertions cover both kinds of old end reader, a wait started after the run changed, an offset write failure, a killed reader, two readers of one end, and one call printing two new stops and one end.
- Point 1: The work, cruise, and cruise issue wait tests check a new stop, the bell and the desktop message with `all`, and no signal for the same stop again (`tests/cli.rs:22569,22609,22708`). The tests also cover two stops, replay from another reader and at the end, a close with more work, waiting and a shown-state write fault (`tests/cli.rs:14570,22754,22786,22839,22894,22940`). The tests fail when work or cruise stops do not signal, a replay rings again, or the cruise end does not signal.
- Points 2 and 3: The by-hand test checks each value, no key, and a wrong value, including the printed value and the bell and desktop output (`tests/cli.rs:22469`). A cruise with a wrong value still reaches its stop without a signal (`tests/cli.rs:22668`). The tests fail for a bell with no key, a by-hand signal that ignores the setting, or a wrong-value line that omits the valid values.
- Code path check: on both live readers, event peek and take, offset writes, queue reads and recording shown stops use the ID check under the end lock (`engine.rs:100-164,1919-2029`, `cruise.rs:295-430`). End reads hold the same lock through output, the offset write and cleanup (`engine.rs:1202-1260`); the test pause is before the lock. A new start holds the lock through clearing the old files, writing the new ID, queue, roster, issue states and settings (`cruise.rs:718-762`). Add protects the read of settings and roles and the later queue and roster writes (`cruise.rs:526-588`); a probe found the same saved ID for the first issue and an added issue. The old issue state fallback read and removed its own end with no bell after its stop had already been shown. The driver path bypasses the check (lead-1); the final queue write loses the shared queue lock (lead-2).
- Point 4: `loop/roles/config.md:120-122` asks one question and gives three choices. `loop/README.md:498-519` gives the values, default and times a signal comes. No mutant for text.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --offline --locked --all-targets --quiet -- -D warnings`, the same Clippy check with `--target x86_64-pc-windows-msvc`, `cargo test --offline --locked --quiet`, `cargo +1.89 test --offline --locked --quiet`, and `git diff --check` all exited 0. Both suites had 937 passes and one ignored test. All eight mutants made the test for their point fail.
- Files (missing, unreadable, not made by the tool, empty): checked by a probe. A missing loop file shows off (not set); an empty or unreadable file shows off (the loop file is not valid). Hand-written `null` and an object name the wrong value and give all three valid values. Missing and unreadable events show lead-3.
- A tool or command failing in the middle: checked by a probe. An end read with stdout set to `/dev/full` exited 2 and kept the end. A normal retry printed the report and rang once. See lead-3 for a failed event read.
- Parallel work: checked by a probe. An old wait and a new cruise can overlap (lead-1). Two stop calls in one cruise can overlap (lead-2). Other issues changing `main` are not used here, because the paths check local run state, not a branch.
- Repository: checked by a probe. Two nested checkouts shared a state root and each got its own report and bell. Submodules, renames and long history are not used here, because the changed code does not read Git trees or history.
- System: checked by a probe on Linux with Git 2.43.0 and paths of 231 and 323 bytes. Other native systems were not run.
- A run started again or stopped in the middle: checked by a probe. A cruise can be stopped, ended and replaced while a reader is paused (lead-1); a failed end read can be retried after an output fault.

## Not verified

- Native Windows and macOS behavior, a file system that ignores case, and another Git version.
- The driver lock overlap was reproduced for `navigate cruise` attach. The other listed callers reach the same unguarded helper but were not each paused in a probe.
