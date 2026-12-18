# Audit: B186, round 02 (lead)

## Verdict

changes needed

## Code state

`Code:` from `blt-loop audit B186`: matches the handoff (HEAD `59357a9e4261248d96deb0eb3673b006910871fa`, diff `6b0de8851b2e`, untracked `441e26ddc6de`). Worktree: `/config/workspace/Billet-b186`. I read the diff from `main` and the round-02 changes in `src/loop/engine/driver.rs`, `src/loop/cruise.rs` and `tests/cli.rs`. No other auditor reports in this round; this is the only report.

## Findings

### lead-1 (P2) A peak wait at close prints a close-wait line and table row

- Kind: normal use
- Where: `src/loop/engine/driver.rs:1195-1252` (`decide_and_act` close step `busy_holder` branch before the peak check at `src/loop/engine/driver.rs:1449`), `src/loop/cruise.rs:216-224` (`table_row`), `tests/cli.rs:13973-14020` (`loop_cruise_peak_hours_close_wait_releases_the_close_lock`)
- Problem: An issue that waits for peak hours at the close step still runs the close-lock branch on each engine tick. Round 02 releases the close lock when `start_named_role` returns early for the peak, but the next tick calls `busy_holder` before the peak check. While another issue closes, the waiting issue prints `Step: closer B1, agent codex, round 01, waits for the close of B2` and sets `waiting-close`; the Issues table then shows `waits for the close of B2` instead of `waits until ...`, because `table_row` checks `waiting-close` before `waiting-peak`. B2's close does not enable B1 to start while B1 is still in peak. The contract says that when no agent is free in peak, cruise waits until the peak ends and prints one line: agent and time. By reading `start_named_role`, a waiting-peak issue also takes and releases the close lock on each tick when no other issue holds it.
- Reproduce: in a copy of the worktree, run the handoff's test `loop_cruise_peak_hours_close_wait_releases_the_close_lock` with its output printed (I replaced the first assertion after `let out = format!("{first_out}{added}{rest}");` with `panic!("{out}")` in the copy). The setup is two prepared issues, `--parallel 2`, fixed clock `2026-12-21T01:30:00Z`, closer list `claude` then `codex` with peak `mon-fri 01:00-04:00`, and `CRUISE_LIMIT_ISSUE=closer:claude:B1`. The output contains `Step: closer B1, agent codex, round 01, waits for the close of B2` between B2's `closer` start and close; B1 still waits until `2026-12-21 04:00 UTC` and B2 closes with `claude`.
- Expected: while B1 waits for the closer peak, it prints only the peak wait line and its Issues row stays `waits until 2026-12-21 04:00 UTC (codex)`; it prints no `waits for the close of B2` line and does not take part in close locking until the peak ends. B2 still closes. The D2 test asserts that B1 has no close-wait line for B2, and a mutant that restores the close-wait check during the peak wait is caught by the test.

## Verified claims

- Gates in `/config/workspace/Billet-b186`, default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0, results 14, 0, 68, 747 (746 passed, 1 ignored), 23, 0, 0, matching the handoff; `cargo +1.89 test --locked --quiet` exit 0 with the same counts. The handoff's flaky `loop_engine_repeated_stop_block_appended_and_printed_once` passed in my full run.
- Targeted tests in a copy, `--test-threads=1`: the six `loop_cruise_peak_hours` tests, `loop_work_peak_hours_start_the_agent_without_a_wait` and `loop_cruise_refuses_allow_peak_on_a_running_run` pass.
- Previous decision D1 (lead-1 of round 01, a peak wait takes no parallel place): `tests/cli.rs:13932` passes with `--parallel 1`; its assertions check the order `closer B1` peak wait, then `dev B2` started, then `closer B2` peak wait, and `cruise-calls` has `dev claude B2` and `lead claude B2`. Mutant in a copy (the `issue_waiting_peak` check removed from `issue_active_place`): the test fails with `B2  waits for a free place` and no B2 call. Caught.
- Previous decision D2 (lead-2, a peak wait at close releases the close lock): `tests/cli.rs:13973` passes; it checks the usage limit line for B1 `claude`, the peak wait line for B1 `codex` until `2026-12-21 04:00 UTC`, B2 `closer` with `claude` closed, no `waits for the close of B1`, B2 status `closed`, and both `closer claude` calls. Mutant in a copy (the close-step `release_run` removed): the test fails with `Step: closer B2, agent claude, round 01, waits for the close of B1`. Caught. A new fault in the same close path is lead-1.
- Previous decision D3 (lead-3, work mode ignores peak hours): `tests/cli.rs:14030` passes at fixed clock `2026-12-21T02:00:00Z`; it checks `Step: dev B1, agent claude, round 01, started`, closer closed, no `waits until`, `Next: none` and status `closed`. Mutant in a copy (`if self.mode == Mode::Cruise && !self.allow_peak` changed to `if !self.allow_peak`): the test fails with `Step: dev B1, agent claude, round 01, waits until 2026-12-21 04:00 UTC`. Caught.
- Previous decision D4 (lead-4, `--allow-peak` refused on a running run): `tests/cli.rs:14066` passes; it checks exit code 2, empty stdout, the exact refusal naming `--allow-peak`, the queue unchanged, and the stop. Mutant in a copy (`|| options.allow_peak` removed from `any_option` in `src/loop/cruise.rs`): the test fails with exit code `Some(0)` instead of `Some(2)`. Caught.
- Round-01 contract items still pass in the full suite: `loop_cruise_peak_hours_choose_the_agent_at_a_fixed_clock`, `loop_cruise_peak_hours_wait_until_a_peak_ends`, `loop_cruise_peak_hours_allow_peak_switch`, `loop_cruise_peak_hours_keep_a_role_that_started_before_the_peak`, the `peak` and `config` unit tests, and the 23 `loop_prompts` tests. Read `loop/README.md` (`## Navigator`), `loop/roles/navigator.md` and `loop/roles/config.md`: they describe the profile key, next agent, one wait line, the switch and cruise-only behavior in Basic English. Text/config points: no mutant.
- D1 to D4 mutants ran in a copy at `/tmp/opencode/b186-audit-r2/copy` with its own target; the changed sources were restored after each and matched the worktree (`diff -rq` exit 0). The copy was deleted at the end.
- `Contract notes`: empty in the handoff; `blt show B186` has no contract note IDs.

## Not verified

- A real wall-clock run crossing a peak boundary in one driver without a restart was not done; the tests use the fixed clock and restart the driver at the next clock. `Peak::peak_end` unit assertions cover the minute boundary.
- Windows and other operating systems were not run; the peak CLI tests are `#[cfg(unix)]`.
- The transient close-lock take and release of a waiting-peak issue on each tick was read in the code, not probed alone; the visible close-wait line and table row are reproduced in lead-1.
