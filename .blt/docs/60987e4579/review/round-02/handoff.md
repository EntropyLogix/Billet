# Handoff: B248, round 02

## Summary

D1 to D6 are fixed.

The cause was that an incomplete start had no owner and `session_running`
used a log file or a PID read error as proof of life. A failed start also wrote
`engine_done` before its stop was saved, and the engine wait printed `running`
without a live role.

The launcher and worker now hold a shared lock on the existing `supervised`
file while they own a session. `session_running` is true only for that held
lock or a live PID. A failed launch saves exit `1`, its end time and a session
record, without `engine_done`. The driver saves the failed stop and recovers a
missing stop before it chooses another role. Engine waits print `running` only
with a live session.

## Changes

- `src/loop/session_state.rs`: `session_running` uses the held session lock or
  a live PID. A missing or unreadable PID and a log without a live owner are
  not running. New lock helpers use the existing `supervised` file.
- `src/loop/session.rs`: writes `supervised` before `info`, holds the session
  lock through start and failure cleanup, saves exit `1`, end time and record,
  and no longer writes `engine_done` on a failed start.
- `src/loop/session/worker.rs`: holds the session lock for its full life. Test
  gate before it saves `pid`.
- `src/loop/engine/driver.rs`: handles a recorded failed start with no saved
  stop before choosing a role. It writes a `failed` stop with `Log: none` and
  `again`/`stop`, and marks the session done only after the stop is saved.
- `src/loop/engine.rs`: work and cruise issue waits print `running` only when
  a session is live. Otherwise they say the driver handles the session state
  and keep a `Next:` line.
- `src/loop/cruise.rs`: the table fallback keeps `waits for the next step` and
  does not use old progress as a running row.
- Tests: seven new tests in `tests/cli.rs`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 live start is not failed by a concurrent wait | `tests/cli.rs:20553` stalls the worker before `pid`, asserts manual wait says `01-dev: running`, no `exit` or `reported`, then lets it go, reports exit `0` once, and a second wait has no result. The existing abandoned info-only test `tests/cli.rs:20467` still reports failed with `Next:`. |
| D1 mutant proof | Removed the held-lock check from `session_running`. `cargo test --quiet --test cli -- --exact loop_session_wait_does_not_fail_a_live_start_before_pid` failed with `01-dev: failed, the session did not start (no pid and no log)`. |
| D2 missing or unreadable PID and logs are not proof of life | `tests/cli.rs:20596` checks empty log, log with text and a `pid` directory in manual wait: no `running`, all end as `gone`, and a live PID still reports running. `tests/cli.rs:20641` checks the same states in cruise: dead rows are not running, the live row stays running, and the engine handles every dead session. `tests/cli.rs:66070` (existing) still passes with the worker lock holding a live session counted. |
| D2 mutant proof | Restored the old log and read-error fallback in `session_running`. Manual wait test failed with `01-dev: running`, `01-designer: running`, `01-architect: running`; cruise test failed with rows `B2` to `B4` as `dev, round 01, running (claude)`. |
| D3 failed start is recovered before a new launch | `tests/cli.rs:20718` reproduces a real spawn failure, makes `stop` a directory so the stop write fails, restores it and restarts. Wait shows `Stop: B1 round 01: failed`, `Log: none`, the `again`/`stop` answers and `Next:`; there is one session and no agent call. |
| D3 mutant proofs | Restoring `engine_done` in the launcher failure save made the test fail after a new dev session started and the issue closed. Disabling the failed-start branch in `process_completed` made the test fail with `Step: dev B1, agent claude, round 01, retry after exit code 1` and another started session. Both were run with `cargo test --quiet --test cli -- --exact loop_work_engine_recovers_a_failed_start_after_a_stop_write_error`. |
| D4 engine wait does not say running for an orphan | `tests/cli.rs:20784` seeds info-only orphan, holds `issue.lock`, runs `session wait B1 --timeout 0`: no `running` and keeps `Next: blt-loop session wait B1`. After the lock is released, wait reports the failed stop and answer choices. A live session PID still prints `running`. |
| D4 mutant proof | Restored unconditional `running` in the wait fallback. `cargo test --quiet --test cli -- --exact loop_work_engine_wait_does_not_report_running_for_an_orphan` failed with `running` and `Next: blt-loop session wait B1`. |
| D5 a real failed start is saved after info | `tests/cli.rs:20849` makes the real launcher fail after `info`. Before any wait it asserts no agent call, no `pid` or `log`, `exit` is `1`, `info` has `ended=`, and `sessions.jsonl` has a dev record with `exit` `1` and an end time. Then wait reports the failed stop with `Log: none`, `again`/`stop` answers and `Next:`. |
| D5 mutant proof | Skipped the launcher failure save after `info`. `cargo test --quiet --test cli -- --exact loop_work_engine_saves_a_real_failed_launch_after_info` failed reading the missing `sessions/01/exit`. |
| D6 cruise table ignores old progress before a stop | `tests/cli.rs:20933` sets `started`, `last-role`, `last-round` and `last-agent` with no live session and no saved stop. The table shows `waits for the next step`, not `running`. |
| D6 mutant proof | Restored the old progress fallback in `table_row`. `cargo test --quiet --test cli -- --exact loop_cruise_table_shows_no_running_row_from_old_progress` failed with `B1  dev, round 01, running (claude)`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`
- `cargo clippy --quiet --all-targets -- -D warnings`
- `cargo test --quiet`: 14, 80, 899 (898 passed, 1 ignored) and 23 tests passed, 0 failed.
- `git diff --check`

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b248
Branch: b248-work-engine-can-hang-after-a-handoff
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff af20ed2e4fc4 untracked e69de29bb2d1
