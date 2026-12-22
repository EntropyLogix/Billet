# Handoff: B263, round 01

## Summary

Stopped `work` and `cruise` from starting a role for a round when that role of that round is already in progress from another source (a report or decision `in progress` that this run did not start, or a live session of another run or of a hand start). Added the `in progress` stop with `wait` and `again`, showed external progress in the `Added:` line of `blt-loop navigate cruise ID`, showed `waits for <role>, round <round>` while waiting, and kept roles started by the current run (and their retries) allowed.

## Changes

- `src/loop/session.rs:1495-1508`: recorded `run_id` in session `info` when the engine starts a role in a run that has `run-id`.
- `src/loop/engine.rs:367-645`: added `ExternalWait`, `parse_external_wait_key`, `waiting_external`, `session_belongs_to_run`, `session_is_foreign`, `record_external_session`, `live_session_source`, `role_verdict_files`, `role_verdict_paths`, `this_run_owns_role`, `ExternalProgress`, `external_role_in_progress`, and `external_next_role_in_progress`.
- `src/loop/engine.rs:2474-2492`, `src/loop/engine.rs:2667-2685`: filtered live session checks with `!session_is_foreign` and printed `waits for <role>, round <round>` when waiting on an external role.
- `src/loop/engine/driver.rs:482-539`: added `refresh_external_waits` and `check_external_role` (called before `pick_role` and again after re-acquiring the issue lock before launch), recorded foreign live sessions before stopping, treated `in-run-{role}-{round}` as owned across retries until `role_done`, handled `wait` and `again` for stop kind `in progress`, ignored foreign sessions in `issue_has_running`, `issue_role_busy`, `issue_active_place`, `unprocessed`, `process_completed`, and failed-start cleanup, and added `external_progress_stop`.
- `src/loop/cruise.rs:231-245`, `src/loop/cruise.rs:765-795`: skipped foreign sessions in `table_row`, showed `waits for <role>, round <round>` in `Issues:`, and added `write_added_lines` so both new cruise runs and additions to running cruise runs report external progress in the `Added:` line for that issue while leaving plain `Added:   ID` lines unchanged.
- `tests/cli.rs:81479-81854`: added helpers `review_with_fingerprint` and `finish_hand_lead_accepted`, plus 6 integration tests covering hand `audit`, `wait`, `again`, normal cruise `lead` and retry, adding to a running cruise run, `work` mode, and a live foreign session.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Hand `blt-loop audit ID` stops cruise with role, round, source, `wait`, and `again`; no second lead starts; `wait` goes on after hand lead ends | `tests/cli.rs:81519` `loop_cruise_stops_when_hand_lead_is_in_progress_and_wait_continues` (passed in `cargo test --locked --quiet`) |
| `again` starts the lead over an `in progress` hand lead | `tests/cli.rs:81599` `loop_cruise_again_starts_lead_over_hand_lead` (passed) |
| Normal cruise lead and retry (leaving `audit-lead.md` `in progress`) are not refused | `tests/cli.rs:81640` `loop_cruise_normal_lead_and_retry_are_not_refused` (passed) |
| `blt-loop navigate cruise ID` says it in the `Added:` line when adding to a running cruise run | `tests/cli.rs:81669` `loop_cruise_adds_issue_to_running_run_with_hand_lead_in_progress` (passed; new-run `Added:` line asserted in `tests/cli.rs:81519`) |
| `work` stops on a hand lead `in progress` and continues after `wait` once hand lead ends | `tests/cli.rs:81710` `loop_work_stops_when_hand_lead_is_in_progress_and_wait_continues` (passed) |
| Live session of another run or hand start stops with `wait` and `again`, shows `waits for lead, round 01`, and goes on after the session ends | `tests/cli.rs:81766` `loop_cruise_stops_on_live_foreign_session_for_role` (passed) |
| Case group and fault proof without fix | Case group: `start_named_role` in `work`/`cruise` for any role with an external `in progress` report/decision (`lead`, `gate`, `audit-{n}`, `contract-audit`) or foreign live session (`designer`, `architect`, `contract-audit`, `dev`, `gate`, `lead`, `audit-{n}`, `closer`). Without the `src/` changes (`git diff -- src/ > tmp/b263-src.patch && git checkout -- src/`), `cargo test --test cli -- loop_cruise_stops_when_hand_lead_is_in_progress_and_wait_continues` failed with exit code 101: cruise printed plain `Added:   B1`, ran `Step: lead B1, agent claude, round 01, started`, and closed `B1` instead of stopping with `wait` and `again`. |
| Legacy cruise dead/running session behavior preserved | Full `cargo test --locked --quiet` passed, including `loop_cruise_handles_dead_sessions_without_reporting_running` and `loop_cruise_reports_failed_start_without_pid_and_log`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed (exit 0)
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: passed (exit 0)
- `cargo test --locked --quiet`: passed (exit 0; 14 + 0 + 91 + 951 + 23 passed, 0 failed, 1 ignored)
- `git status -s`: only `src/loop/cruise.rs`, `src/loop/engine.rs`, `src/loop/engine/driver.rs`, `src/loop/session.rs`, and `tests/cli.rs` modified; no untracked files.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: not run (not requested; Linux environment).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b263
Branch: b263-do-not-start-a-role-that-already-runs-by-hand
Fingerprint: HEAD 80a28fa35867602a3d688df8bf74bf607e9c5c64 diff 7fd6105d6bcd untracked e69de29bb2d1
