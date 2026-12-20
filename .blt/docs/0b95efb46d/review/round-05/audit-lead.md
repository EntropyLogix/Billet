# Audit: B228, round 05 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ce893c41d7b1149b653b9559d1f1359c200cfb27`, diff `8eddc51773a3`, untracked `e69de29bb2d1`. The audit copy was removed. `git status --short` in the issue worktree did not change.

## Findings

### lead-1 (P1) An old issue wait can print stops from a new cruise

- Kind: normal use
- Where: `src/loop/engine.rs:1830-1859,1892-1898`
- Problem: The live event read and offset write are not tied to the run ID check. Another reader can finish and remove the old cruise and a new cruise can start after that check. The old issue wait can then take events from the new cruise. The check under the end lock at `src/loop/engine.rs:1132-1133` protects the end, not the live read.
- Reproduce: In a copy, start a cruise for B1 and B2. Stop only B1. Start `session wait B1` and pause it after it sees that B1 is done, before it takes live events. The probe used `BLT_LOOP_TEST_CLOSE_GATE` and suspended only the waiting process at that point. Stop the rest of the cruise and read its end with `navigate cruise`. Start a new cruise for proposed B3, let it print its stop, then resume the old wait. The old wait exited 0 with `Stop: B3 round 00: not ready: proposed` and `Next: blt-loop session wait B1`. Stderr was empty; B3's stop had already been shown. No product code was changed for this probe.
- Expected: The old wait prints only `Next: none`, does not take B3's events or write an offset for them, and gives no signal for B3.

### lead-2 (P2) The tests do not check the run ID on add

- Kind: normal use
- Where: `src/loop/cruise.rs:555-568`; `tests/cli.rs:62428-62436`
- Problem: The existing tests pass if the state made when adding an issue to a live cruise has an empty run ID. A reader of that state then uses the older fallback.
- Reproduce: In a copy, change only the add path to pass an empty run ID. Run `loop_engine_cruise_add_options_and_ended_read` and `loop_session_wait_keeps_its_own_cruise_run`. Both pass. A direct check in the same add test passed on the real code: the added issue's `run-id` matches the cruise ID.
- Expected: The tests fail if adding an issue does not save the ID of the cruise it joins. This is a test gap, not a fault seen on the real add path.

## Verified claims

- Scope: D1 and its effects only, per `feedback-4.md`. The other contract points passed in round 04 and were not reopened. The handoff lists no contract notes.
- `loop_session_wait_keeps_its_own_cruise_run` passed. Its assertions at `tests/cli.rs:23105-23132` check that an old wait started after a new cruise has ended prints no new stop or end, gives no bell, and leaves the new end for `navigate cruise`. A mutant that picks the current run over the saved one failed at line 23112.
- `loop_cruise_old_end_reader_keeps_a_new_run` passed for both `navigate cruise` and `session wait` (`tests/cli.rs:23012-23069`). Both protect the new end when an old reader has reached the end lock. The live replacement probe in lead-1 found the case before a live event read instead.
- Start and add: `src/loop/cruise.rs:557-568,709-714` pass the ID to the issue state writer at `src/loop/engine.rs:1319-1322`. The add test passed. The add mutant survived as noted in lead-2; the direct check confirmed the real add path.
- Files: checked by a probe for an issue state with no `run-id` field. Its wait still read its own end, gave no bell and removed the ended cruise. Unreadable, empty and foreign files were not used here, because D1's legacy case is a valid old file with no field.
- A tool failing in the middle of a change: not used here, because the round does not change the existing end write or cleanup order.
- Parallel work: checked by a probe with two cruise readers and a new cruise in the same project (lead-1). Other issues changing `main` were not used here, because the run ID and events do not use `main`.
- Repository layout and history: not used here, because the changed reads use the same project state paths as before.
- System: not used here for runtime path or lock tests on other systems, because the probe controlled the reader on Linux. Windows target Clippy passed.
- A run started again or stopped in the middle: checked by a probe that stops the old cruise, reads its end and starts the next cruise while a wait is paused (lead-1).
- Gates passed: `cargo fmt --all -- --check`, `cargo clippy --offline --locked --all-targets --quiet -- -D warnings`, the same Clippy gate for `x86_64-pc-windows-msvc`, `cargo test --offline --locked --quiet`, `cargo +1.89 test --offline --locked --quiet`, and `git diff --check`.

## Not verified

The live replacement case was not run on Windows or macOS. Its timing and output were verified on Linux.
