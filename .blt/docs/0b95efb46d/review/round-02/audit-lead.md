# Audit: B228, round 02 (lead)

## Verdict

changes needed

## Code state

The code matches the handoff: `HEAD ce893c41d7b1149b653b9559d1f1359c200cfb27 diff d1408c4bcbea untracked e69de29bb2d1`. I read the diff from the branch base and ran the probes in a scratch copy. No contract notes are listed.

## Findings

### lead-1 (P1) Two readers can finish the same cruise

- Kind: normal use
- Where: `src/loop/cruise.rs:386-414,445-450`; the issue reader also removes the run at `src/loop/engine.rs:1742-1754`.
- Problem: each reader can see `end` and act on it. The event lock guards the event offset, not the end signal or the removal of the run. A second reader can signal for the same end without printing `Run ended:`. If it starts a new cruise after reading that end, the old reader can remove the new cruise's state.
- Reproduce: with `signal: "bell"`, leave an unread proposed-issue stop in a stopped cruise. Hold `stop-shown.guard` with `File::lock`, launch `navigate cruise`, and wait for its stdout through `Next: none`. It has printed the stop and `Run ended:` but is waiting to record the stop. Run `navigate cruise` again before releasing the lock. The second call prints only `Next: none` and rings once; after release the first rings twice. Repeat with `navigate cruise NEW_ID` as the second call (`BLT_LOOP_INTERNAL=1 BLT_LOOP_WAIT=0` to hold the new driver). It prints `Added:`, and the new `settings` file exists until the first call resumes and removes it.
- Expected: the end is handled and signaled once. A reader for the old run does not remove the new run's state.

### lead-2 (P1) A cruise restart can signal twice for new stops in one call

- Kind: normal use
- Where: `src/loop/cruise.rs:409-414,445-450,708-716` and `src/loop/cruise.rs:386-388`.
- Problem: the read of the old end and the wait on the new run each give a stop signal. The limit is one stop signal per call, not one per run read by that call.
- Reproduce: with `signal: "bell"`, start a cruise on proposed B1 without taking its stop (start with `BLT_LOOP_INTERNAL=1 BLT_LOOP_WAIT=0`, then run the cruise driver and wait for its stop in `events`). Run `navigate cruise stop`, then `navigate cruise B2` with B2 also proposed. The second call prints both stops and the old `Run ended:` line. It exits 0 with stderr bytes `[7, 7, 7]`.
- Expected: two bells: one for the new stops in the call and one for the old run's end.

## Verified claims

- D1: `tests/cli.rs:22858-22887` checks a first ring, silence when a different issue reader reprints the stop, and one ring when it prints an old and a new stop. My probe also read a stop with signals off, switched to `bell`, and confirmed an issue wait reprinted that stop in silence.
- D2: `tests/cli.rs:22910-22935` checks that a stop first shown by an issue wait is reprinted at the end with only the end bell. My probe with a new unread stop at the end got both bells. See `lead-1` and `lead-2` for two other end cases.
- D3: `tests/cli.rs:22948-22970` blocks the write in `work` and cruise issue waits and checks exit 0, the stop, and `Next:` with no signal. My probe made `stop-shown` a directory to block the rename in `navigate cruise`; the end read still printed the stop, the end and `Next: none` with both bells.
- D4: `tests/cli.rs:14575-14610` checks that reading a close while another issue is running gives neither a bell nor a notification.
- D5: `tests/cli.rs:22811-22826` checks that two new stops in one event batch give one bell. `lead-2` covers stops read from two runs in one call.
- Contract point 1: the tests for `work`, cruise wait and cruise issue wait check a new stop and a second read; the waiting test checks silence (`tests/cli.rs:22569-22782`). `src/loop/engine.rs:557-602` uses one shown list per event stream for all readers. Keep the point as written; the two findings need code changes.
- Contract points 2 and 3: `tests/cli.rs:22469-22563,22668-22702` check the manual wait with `all`, `bell`, `off`, no key and a wrong string. They check the `config --show` line and a cruise run with the wrong value. `src/loop/config.rs:1338-1354` also checks that validation allows wrong values of other JSON types. Keep both points as written.
- Contract point 4: `loop/roles/config.md:120-122` asks one question; `loop/README.md:498-519` gives the choices and when the signal comes. `tests/cli.rs:16950-16968` checks that both texts include the setting. Keep the point and the current scope.
- All gates passed: `cargo fmt --all -- --check`, `cargo clippy --offline --locked --all-targets --quiet -- -D warnings`, the same Clippy check with `--target x86_64-pc-windows-msvc`, `cargo test --offline --locked --quiet`, `cargo +1.89 test --offline --locked --quiet`, and `git diff --check`. Each test suite had 932 passes and one ignored test.
- Mutants caught: D1, stop scanning the batch at the first known stop (missed bell); D2, skip the end signal when the batch has only old stops (missed bell); D4, signal for a close before the end (extra bell); D5, give a second stop signal for two new stops (extra bell). Each named test failed on its signal assertion.
- No new mutant for D3, checked by a forced write failure and a rename failure. No new mutants for the other settings, manual wait, or text: those paths did not change in round 02 and the gates ran their tests. The restart and overlap findings came from probes, not mutants.

## Not verified

- No native Windows or macOS run. The Linux tests check the desktop command with a stand-in, not delivery by a desktop.
