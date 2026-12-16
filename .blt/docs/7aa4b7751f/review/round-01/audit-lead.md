# Audit lead: B126, round 01

Code: matches the handoff (HEAD 8c59caa, diff 34d4967c4368, untracked e9fafc30af83). No other reports (lead only).

## Findings

- **lead-1** P3, normal use. `src/hold.rs:8-31` `pid_running` (unix) uses `kill(pid, 0) == 0`. A live process of another user gives EPERM, so it counts as gone. Reproduce: hold file with `pid: 1`, run `blt add Y` as a non-root user: "a number hold is left behind ... (process 1)", `Next: remove ...`. Expected: a process that exists (EPERM) counts as running. (The old function in `session_state.rs` had the same rule; now the hold relies on it.)
- **lead-2** P3, normal use. No test fails when `hold::acquire` ignores an active hold. Mutant: `acquire` never returns the "a number hold is active" error. `cargo test --test cli hold` still passes (4 tests). Expected: a test that a second `sync`/`receive`/`contribute` (or `acquire`) refuses while a hold is active.
- **lead-3** P3, rare system. `hold::acquire` checks the state, then writes (`src/hold.rs:150-170`): not atomic. Two runs that start together can both pass; the first run's Drop then leaves the hold to the second. Not reproduced (see Not verified).

## Verified claims

- Gates: `cargo test --locked` passes (581 CLI, 23 snapshot, all ok) — run by me. fmt, clippy and the 1.89 run: not rerun; taken from the handoff, not verified.
- `add` refused during an active hold, with `Next: wait for it to end`: test `number_hold_refuses_add_and_update_number_only` read and run. No Git on PATH: in that test (read).
- Left-behind hold in `blt` and `blt check` with `Next:`: probe (garbage file, pid 1) printed `Next: remove .blt/.hold.tmp-hold`. Hold as a directory: `check` reports it with `Next:`, `add` refuses.
- Hold removed after a stop and receive leftover worktree: read the named tests; they pass in the full run. Not probed by hand.
- Mutants: M1 `add` uses plain `registry` (no hold check): caught by 2 tests. M2 `acquire` ignores an active hold: NOT caught (lead-2). Other behavior points (check report, worktree cleanup, sync/contribute ignore of hold in the dirty check): no mutant, time; covered by named tests only.
- First-round cases: files missing/unreadable/garbage/directory: checked by a probe. Failure in the middle: hold written with `atomic_write`; Drop checks the PID: read only. Parallel work: not probed (lead-3). Submodules/renames/long histories, other OS, case-insensitive file system: not used here, because the hold is one file in `.blt/` and no probe fits. Run again/stopped: the SIGTERM/INT tests cover it (read).

## Not verified

- lead-3 race: confirm with two `blt-loop sync` runs started at the same moment.
- Windows branch of `pid_running` (not built here).
- `receive --audit-only` also takes the hold (preflight, `src/loop/receive/preflight.rs:170`); the contract names `receive` without exception. Taken as intended.

## Verdict

accepted-with-findings pending the person's choice (all findings P3).
