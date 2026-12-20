# Audit: B236, round 04 (lead)

## Verdict

accepted

## Code state

Matches the handoff: `HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff 80a5a6bc61e9 untracked e69de29bb2d1`. Read the worktree diff from its base. Tests, probes and mutants left the worktree unchanged.

## Findings

None for this round. Round 03's test gap after a successful claim stays a proposal, as that round decided.

## Verified claims

- Round 03 D1: `loop_cruise_fresh_start_joins_live_run_on_shared_issue` passed. Its gate holds the second call before its first issue read. The developer marker opens the gate only after the shared issue is busy. The checks cover the shared ID alone and with a new ID: exit `0`, `Already in the run:`, `Added:` only for the new ID, the same run ID, and one queue entry per issue (`tests/cli.rs:24323-24429`). A separate probe with the new ID first on the command line also passed.
- `src/loop/cruise.rs:1505-1514` checks for the live run under the existing end lock before a busy refusal and retries through `running_run`. `loop_engine_cross_mode_refusals` checks the same busy message and no new run when no cruise is live (`tests/cli.rs:66600`). The add path still checks for a busy issue outside its queue (`src/loop/cruise.rs:866-890`). `loop_cruise_two_fresh_starts_join_one_run` checks two distinct IDs under one run ID (`tests/cli.rs:24259`). The last live check and queue write share the existing lock (`src/loop/cruise.rs:1650-1724`); the diff adds no lock type or state file.
- Answer and driver: the answer saves its kind and ID before unlock (`src/loop/answer.rs:306-329`). The answer and old-driver tests check no new driver, events or stop on replacement and restart of the same live cruise (`tests/cli.rs:23678,23915`). The preparation tests check no claim or worktree, handoff or role writes after replacement, and a blocked stop during claim (`tests/cli.rs:24017,24169`). The same guard spans the claim, worktree and handoff in `src/loop/review_role.rs:773-910`.
- Files: checked by a probe. `loop_cruise_failed_events_read_keeps_the_end` covers missing and unreadable `events` and a late failure after a live wait (`tests/cli.rs:24442-24598`). In a separate probe a directory in place of `events` gave exit `2`, its path, no bell and a kept end. Restoring the file gave one end and one bell. A live run with no `events` and an ended run with a readable empty file did not give read errors.
- Command fails during a change: checked by a probe. `loop_cruise_live_add_failed_cleanup_keeps_all_state` and `loop_cruise_failed_new_start_keeps_old_run_and_events` force failed writes and check that the old state and queue stay and no new issue state is left (`tests/cli.rs:73060,73140`).
- Parallel work: checked by a probe. A waiting fresh start joined after `main` moved. A concurrent cruise in a separate root kept its queue and ID when the outer cruise joined, stopped and ended.
- Repository: checked by a probe with a nested checkout in a local submodule and a rename on `main`. Long history is not used here, because the run checks do not traverse history.
- System: checked by a probe with a long path and spaces on Linux, Git `2.43.0`. Windows Clippy passed; no run on the other systems listed below.
- Run stopped or started again: checked by a probe. The answer, driver and preparation tests stop or replace the run while a command is held at a gate. The late read test and the file probe retry a failed read without losing the end.
- Normal output: the full suite ran the start, add, answer, stop and end checks. For example, `loop_cruise_stops_after_changes_needed_and_goes_on` checks the start, answer and end lines; `loop_cruise_prints_the_report_after_each_close_and_end_lines` checks the last report and end order; `loop_engine_cross_mode_refusals` checks `Stopped:`. The shared and distinct start tests check normal add text.
- Mutants: reading the answer ID after unlock failed at `tests/cli.rs:23828`; taking the current ID after the driver wrote its PID failed at `23999`; retrying only for one ID failed at `24381` in the add case; treating missing end events as empty failed at `24530`. Taking out the new live check also failed at `24381` in the shared-only case, with the old busy refusal. Text, documents and the reuse of locks need no separate mutants.
- Gates: `cargo fmt --all -- --check`, `git diff --check` and `cargo clippy --locked --offline --all-targets --quiet -- -D warnings` passed. The same Clippy check passed for `x86_64-pc-windows-msvc`. Both `RUST_TEST_THREADS=8 cargo test --locked --offline --quiet` and the same command with `cargo +1.89` passed: 14 lib, 79 bin, 885 CLI (1 ignored), 23 loop prompts. No contract notes and no other auditor reports.

## Not verified

- Runtime on macOS or Windows, on another Git version, or on a case-folding file system.
