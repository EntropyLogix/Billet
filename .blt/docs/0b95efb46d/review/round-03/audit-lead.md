# Audit: B228, round 03 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `ce893c41d7b1149b653b9559d1f1359c200cfb27`, diff `63bef2e79d3d`, untracked `e69de29bb2d1`. I read the diff against the merge base, `blt show B228`, and the two earlier decisions. There are no contract notes to check.

## Findings

### lead-1 (P1) An old reader can take the end of a new cruise

- Kind: normal use
- Where: `src/loop/engine.rs:82-107,1771-1777,1808-1809`; `src/loop/cruise.rs:428-448`.
- Problem: The claim checks `end` again under the lock, but it checks a path shared by all runs. It does not check that the run at the path is the one the reader saw. Both `navigate cruise` and `session wait` can read and remove a later run. This is round 02 D1.
- Reproduce: In a scratch repo with `signal` set to `bell`, hold `cruise.end.lock` and start a reader of an ended cruise. Stop the reader with `SIGSTOP` while it waits for the lock. Free the lock, read the old end in another `navigate cruise`, then start and stop a new cruise. Resume the first reader. With `navigate cruise` it prints the new run's end and rings; with `session wait` for the old issue it prints the new issue's end without ringing. In both cases it removes the new run's directory.
- Expected: The old reader cannot take, print, signal or remove the new run's end. The next reader of the new run can still read that end.

### lead-2 (P1) A failed end read can strand the cruise end

- Kind: forced failure
- Where: `src/loop/engine.rs:96-121,1030-1035,1097`; `src/loop/cruise.rs:433-455,586-593`.
- Problem: After the rename, only the reader that made it knows where to read the end. If it fails or exits before output, later calls treat the left-over directory as an active claim. They print only `Next: none` and do not read or signal the end.
- Reproduce: With `signal` set to `bell`, make `events.loop-tmp` a directory in an ended run. `navigate cruise` exits 2 with no output after the rename. Remove the fault from `cruise.ended.*` and run `navigate cruise` again: it exits 0 with only `Next: none` and no bell; `Run ended:` is still unread in the moved directory. The same retry result follows if a reader is killed while it waits on `events.guard` after the rename.
- Expected: If the first reader leaves before it prints the end, a new call can read that same end and give one end signal. A live reader still has sole claim, and a new run is not touched.

## Verified claims

- Round 02 D1: `loop_cruise_end_claim_signals_once_and_keeps_a_new_run` and `loop_cruise_issue_wait_claim_keeps_a_new_run` pass. They cover a new live run after the old reader has taken the end. They do not cover a new end before the old reader takes its claim; see lead-1.
- Round 02 D2: `tests/cli.rs:23129` checks two new stop blocks, one old end, and exactly two bells. It passes.
- Round 01 D1-D5: the cross-reader, end replay, failed signal state write, close-only, and two-stop tests pass (`tests/cli.rs:22839,22894,22940,14570,22786`). `loop_engine_cruise_session_wait_signals_a_new_stop_once` also passes.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --offline --locked --all-targets --quiet -- -D warnings`, the same Clippy check for `x86_64-pc-windows-msvc`, `cargo test --offline --locked --quiet`, `cargo +1.89 test --offline --locked --quiet`, and `git diff --check` all exit 0. Each full suite has 935 passes and one ignored test. All handoff tests pass.
- Point 1 mutants: tests catch missing work and cruise stop signals, a repeated stop signal, a missing end signal, a signal just for a wait or close, and a second stop signal in a restart call. The end claim failures are covered by probes.
- Points 2 and 3 mutants: tests catch a desktop message in bell mode, a bell with no key, an always-on signal for a loop by hand, and refusal of a wrong value. `loop_session_wait_signals_follow_the_signal_setting` checks the five cases in `config --show` and the bell and desktop output of a loop by hand.
- Files (missing, unreadable, not made by the tool, empty): checked by a probe. A missing file or a directory at the loop file path shows off (not set). An unreadable or empty file shows off (the loop file is not valid). A file made by hand with an object, `null` or `"Bell"` for `signal` shows the wrong value and the three valid values.
- A tool or command failing in the middle: checked by a probe. A bad `events.loop-tmp` strands the end after the rename; see lead-2.
- Parallel work: checked by a probe. Two readers of one end and a new cruise between reads show the stale claim in lead-1. Changes to `main` are not used here, because end state is read from the state directory, not the branch history.
- Repository: checked by a probe. Two nested checkouts read their own end and each gives one bell. Submodules, renames and long histories are not used here, because no submodule or git history is read in this change.
- System: checked by a probe. Both paths of length 232 and 330 in the nested checkout probe work with Git 2.43.0 on Linux. See Not verified for other systems.
- A run started again or stopped in the middle: checked by a probe. Restart during an old reader and stopping a new cruise show lead-1. Killing the reader before final output and retrying show lead-2.
- Point 4: `loop/roles/config.md:120-122` asks one question with all three values and keeps the other keys. `loop/README.md:498-519` gives the default, values, and the times a signal comes. No mutant for these text checks.

## Not verified

- Native Windows and macOS file locks and notifications, a file system that ignores case, and a second Git version were not run. The probes use Linux; a native run is needed for those cases.
