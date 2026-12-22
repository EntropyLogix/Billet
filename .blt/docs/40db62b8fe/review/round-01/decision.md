# Decision: B252, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Make the real launch test wait for the second session's `info`

- Change: from `lead-1`. After `answer again`, wait until `sessions/02/info` is a file (not only until `sessions` has two entries) before the asserts.
- Where: `tests/cli.rs:22737-22743` (`loop_work_engine_saves_a_real_failed_launch_after_info`).
- Done when: the test has no assert between the directory count and the written `info`; two full runs of `cargo test --locked --offline --quiet` pass, with both results in the handoff.

### D2 (P2) Test `session stop` with a held live lock and a saved `exit`

- Change: from `lead-2`. Add a test where the live lock of `supervised` is held, no process runs and `exit` is saved. `session stop` returns 0, stops the run, and does not print `is still starting`.
- Where: `tests/cli.rs` (new test); behavior at `src/loop/session.rs:2668-2673`.
- Done when: the test passes, and it fails when the `if dir.join("exit").is_file()` block is removed (mutant result in the handoff).

### D3 (P2) A bad `supervised` file of an ended session does not block stop or wait

- Change: from `lead-3`. Case group: `supervised` is a directory, a FIFO or unreadable, and the session has a saved `exit` and no running process. Then `session stop` treats the session as idle, and `session wait` does not end its loop with an error for this session. Sessions with no saved `exit` keep the refusal and the error with `Next: check the session files in ...`.
- Where: `src/loop/session.rs:2656-2666` (`session_stop`), `src/loop/session.rs:2019-2029` (`session_report`).
- Done when: tests for an ended session with a directory and an unreadable `supervised` file show `session stop` exit code 0 and `session wait` with no `cannot check live lock` line; `loop_session_wait_and_stop_report_damaged_supervised` still passes.

### D4 (P3) Give a next step on resume refusals for a bad `supervised` file

- Change: from `lead-4`. Both refusals in `session_answer` for a missing or bad `supervised` file print a `Next:` line with an action the person can take.
- Where: `src/loop/session.rs:2443-2459`; `tests/cli.rs` (`loop_session_answer_refuses_missing_or_damaged_supervised`).
- Done when: the test checks the `Next:` line for the missing file and for the directory.

## Rejected points

| Point | Reason |
| --- | --- |
| `cruise stop` during an engine launch before PID (`stop_sessions_of`) | Not verified, and the contract names a manual start only. Not a change for this round. |
| Missing test for the check after open in `open_supervised` | It guards a change of the path between two calls; no stable test can make it. The contract cases are caught by other mutants. |

## Decided by the person

No contract point changed. No question to the person: all changes are inside the contract (the five named cases and the full suite).

## Sources

- `.blt/docs/40db62b8fe/review/round-01/audit-lead.md` (only report; no other auditors in this round).
- `.blt/docs/40db62b8fe/review/round-01/handoff.md`.
