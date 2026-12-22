# Audit: B252, round 02 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B252` printed `Code: matches the handoff (HEAD 5740ace442a176068acef8c04872ab1939a4809d diff 82443b4c45b1 untracked e69de29bb2d1)`. I read the diff of `src/loop/engine/driver.rs`, `src/loop/session.rs`, `src/loop/session_state.rs` and `tests/cli.rs` against `HEAD` in `/config/workspace/Billet-b252`.

## Findings

### lead-1 (P3) The handoff gives one full-suite run; round-01 D1 asked for two

- Kind: normal use
- Where: `.blt/docs/40db62b8fe/review/round-02/handoff.md` (Evidence, "Required gates" and "Checks run").
- Problem: Round-01 D1 "Done when" says two full runs of `cargo test --locked --offline --quiet` pass, with both results in the handoff. The handoff names one run only.
- Reproduce: Read the handoff. Then I ran `cargo test --locked --offline --quiet` two times in the worktree: both exit 0, each with 14, 0, 92, 949 (+1 ignored), 23 passed and no failure.
- Expected: Both results in the handoff. My two runs give the missing proof; the code needs no change.

## Verified claims

- Gates (worktree): `cargo fmt --all -- --check` exit 0; `git diff --check` exit 0; `cargo clippy --locked --offline --quiet --all-targets -- -D warnings` exit 0; full suite two times, exit 0 both times (see `lead-1`).
- D1 (real launch race): `tests/cli.rs:22816-22818` now waits until `sessions/02/info` is a file; no assert runs before it. Both full runs passed this test.
- D2 (held lock with `exit`): `src/loop/session.rs:2678-2682` makes the session idle. `loop_session_stop_ignores_a_held_lock_after_exit` passes. Mutant (copy in a temporary directory): remove the `exit` block: the test fails with `the session 01-dev is still starting and cannot be stopped yet.`; `loop_session_stop_refuses_while_start_holds_lock_before_pid` still passes.
- D3 (ended session with a bad `supervised`): `src/loop/session.rs:2021` (`session_report`) and `src/loop/session.rs:2663-2666` (`session_stop`) treat a live-lock error as idle only when `exit` is a regular file; with no `exit` the error and `Next: check the session files in ...` stay. `session_wait` now prints that `Next:` for `error` before `busy` (`src/loop/session.rs:2271-2275`). Mutants:
  - `session_report` without the `exit` arm: caught by `loop_session_wait_and_stop_accept_ended_damaged_supervised`.
  - `session_report` arm without the `exit` condition: caught by `loop_session_wait_and_stop_report_damaged_supervised`.
  - `session_stop` without the `exit` arm: caught by `loop_session_wait_and_stop_accept_ended_damaged_supervised`.
  - `session_stop` arm without the `exit` condition: caught by `loop_session_wait_and_stop_report_damaged_supervised`.
- D3 case group, checked by a probe test in a copy (cases not in the new tests): one run with session `01` ended (`exit` `0\n`) whose `supervised` is a FIFO, and session `02` with a held live lock and no `exit`. `session wait --timeout 2` ends after 50 ms with `01-dev: ended, exit code 0` and `01-lead: running` (no hang, no `cannot check live lock`). A second `session wait --timeout 1` prints `01-lead: running` and `Next: ... (the sessions still run)`, so wait still waits for the other session. After `02` gets `exit`, `session stop` exit 0 (`No session of B1 was running.`). With the `exit` of `01` removed, `session stop` exit 2 with `cannot check live lock of 01-dev (supervised is not a regular file).` and the `Next:` line, as for a session with no `exit`.
- D4 (resume refusals): `src/loop/session.rs:2444-2464` gives `Next: check the session files in <state>/sessions` on both refusals; `loop_session_answer_refuses_missing_or_damaged_supervised` asserts `next` for the missing file and for the directory, and that `answered`, `exit`, `reported` and the question do not change. Text point: no mutant.
- Round-01 work on the five contract cases: code unchanged since round 01 except the lines above (`session_failed_start`, `open_supervised`, the gate in `driver.rs:2023`); its tests pass in both full runs. Round-01 mutants for these points are in `.blt/docs/40db62b8fe/review/round-01/audit-lead.md`; I did not run them again, because this round did not change those lines.
- Race of `session stop` with `session answer` on the new `exit` idle result: not reachable, because `session_answer` holds the report lock (taken at `src/loop/session.rs:2361`) until after it removes `exit` and starts the process (`src/loop/session.rs:2498-2527`), and `session_stop` takes every report lock first (`src/loop/session.rs:2642-2659`).
- Engine path: `session_running` (`src/loop/session_state.rs:205-210`) treats a failed `open_supervised` as not held and `session_process_running` returns false when `exit` exists, so `wait_work` sees an ended damaged session as ended (code reading).
- Contract notes: the contract has none; the handoff says `None`.
- Disputed points in the handoff match the round-01 rejected points.

## Not verified

- `cruise stop` during an engine launch before PID (`stop_sessions_of`, `src/loop/session.rs:2588-2608`): rejected in round 01 as outside the contract; not probed. A probe holding a launch at `BLT_LOOP_TEST_LAUNCH_PAUSE_FILE` while `navigate cruise stop` runs would show it.
- No Windows runtime and no Windows-target lint this round; round 01 linted the Windows target, and this round adds no platform code.
