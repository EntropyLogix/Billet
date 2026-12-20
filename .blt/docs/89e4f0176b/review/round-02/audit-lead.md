# Audit: B236, round 02 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD 45779a165621f40cae59cf33f821e434d22e8a7a diff 3aa4c9d1184d untracked e69de29bb2d1`. `git diff --check` passed. The probes and mutants did not change the worktree.

## Findings

### lead-1 (P1) Old preparation takes its run ID from the replacement

- Kind: forced failure
- Where: `src/loop/engine/driver.rs:1843-1862`, `src/loop/session.rs:1170-1200`.
- Problem: After the driver drops the issue lock, `prepare_dev` can wait on `dev-prepare.lock`. It then reads the kind and ID from the issue's current run, not the driver's run. A new cruise gives it the new ID; a new work run gives it no cruise check. In both cases the old driver claims the issue and creates its worktree and handoff. The driver's later check is too late; it only prevents a role from starting.
- Reproduce: Pause the old driver just after it locks `dev-prepare.lock`, with a lock probe. Remove its `driver.pid` to force recovery, stop and read the old end, then start a run for the same issue with `BLT_LOOP_INTERNAL=1`. Open the gate. With either a new cruise or a work run, the old driver exited `0`; the issue went from `open` to `claimed`, and a worktree and handoff appeared. No role started. With no replacement run, the probe left the issue open.
- Expected: Preparation uses the old driver's run ID across the wait. A missing or replaced run cannot give the old driver permission to claim the issue or write a worktree or handoff.

### lead-2 (P1) Old preparation can take and clear a later claim

- Kind: forced failure
- Where: `src/loop/review_role.rs:773-840`.
- Problem: The first run check drops its lock before `blt claim`. The old process can claim after the run is gone. Its later rollback treats any claim by `dev` as its own, so it can clear a different claim in the new run. The existing test checks only the final status with no other claimant.
- Reproduce: Pause `blt claim` before it writes. Recover and finish the old cruise, then start a new cruise with the same issue and no driver. Let the old claim write, but pause the command again before it returns. The new run's issue changed from `open` to `claimed`. Release that claim and claim the issue again as `dev`. Let the old command return. The probe saw the new `claim_id` change to `null`.
- Expected: No claim or claim transfer from the old preparation can write after its run is gone. A later claim stays intact, even if it uses the same role name.

## Verified claims

- Round 01 D1 is done. `loop_cruise_failed_events_read_keeps_the_end` passed. A late-read probe passed for both `navigate cruise` and `session wait`: pause before the live take, stop the run, and make `events` missing or a directory at the third event lock. Both readers left the end on exit `2`, named the path, and sent no signal. Retry showed the end once. `navigate cruise` rang once; `session wait` kept its usual output and sent no bell. A new start also kept a prior end on both read errors and showed it on retry. An empty readable file did not block the start.
- Round 01 D2 is done. `loop_cruise_old_answer_starts_no_new_driver` passed for a new cruise with a different issue, a new cruise and work run with the same issue, and the same live cruise. A probe also passed with no replacement run. The stopped cases kept the cruise `Next:` and did not start another driver.
- Round 01 D3 is not done. `loop_cruise_old_driver_prepare_leaves_the_new_run` passed at `tests/cli.rs:24087`, but probes at the earlier preparation lock and on both sides of the claim write found `lead-1` and `lead-2`. `loop_cruise_old_driver_acts_only_on_its_own_run` passed when the old driver paused before its first tick.
- `loop_cruise_two_fresh_starts_join_one_run` passed. The live-run check and publish use the same existing end lock at `src/loop/cruise.rs:1651-1670`. The second start retries through the add path at `src/loop/cruise.rs:1365-1382`. The diff adds no lock or state file.
- Old-code checks in a copy: saving the offset again, reading the kind after unlock, and dropping the run ID passed to `dev` each gave exit `101` at the end, `Next:`, and claim checks named in the handoff.
- Mutant in a copy: choosing the cruise `Next:` only if the driver check finds the old run was caught by the unmodified answer test at `tests/cli.rs:23810`. D1 and D3 have no other mutants because the audit probed their failure paths. Fresh start was not changed for this round.
- Checks: `cargo fmt --all -- --check`; `cargo clippy --locked --offline --all-targets --quiet -- -D warnings`; the same Clippy check for `x86_64-pc-windows-msvc`; and `cargo test --locked --offline --quiet` on stable and Rust 1.89 all passed. Each full run had 999 passes and 1 ignored test. `cargo test --locked --offline --quiet --test cli loop_cruise` passed all 91 tests, including checks for normal start, add, answer, stop and end output.
- No contract notes. No other auditor reports were in the round.

## Not verified

- Runtime on macOS or Windows. The probes ran on Linux.
