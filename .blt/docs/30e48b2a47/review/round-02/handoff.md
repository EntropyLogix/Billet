# Handoff: B292, round 02

## Summary

Round 01 items D1 and D2 are fixed. `prepare_dev` now checks the program at the start path after its wait and before it spawns `dev`. The closer tests now check the exact `result` line for the same version and for another version.

## Changes

- `src/loop/session.rs`: `prepare_dev` calls `process::check_program` right after the gate and `start_path()`, before the `dev` spawn. On failure it returns `refuse_next` (exit 2, same reason text, reason kept for the engine). The lock is dropped on return.
- `src/loop/engine/driver.rs`: `failed_start_stop` now sets `retired` when the program check fails after the stop is written. Cause: a refused `dev` prepare wrote the `failed` stop but the engine stayed alive; the contract says it ends.
- `tests/cli.rs`: D1 and D2 tests (below). The same-version closer test now requires `Commit: ` and no `Not committed: `.

## Evidence

| Item | Evidence |
| --- | --- |
| D1 manual start | `loop_session_start_refuses_when_program_has_another_version`: program replaced by rename at `BLT_LOOP_TEST_DEV_PREPARE_GATE` with a script that logs its arguments and prints `blt-loop 0.0.0`. Exit 2, same reason text, log has no line starting with `dev `. |
| D1 engine | `loop_engine_work_does_not_call_other_version_with_dev`, `loop_engine_cruise_does_not_call_other_version_with_dev`: same replacement at the gate. `failed` stop with the version `Reason:`, engine pid gone, log has no `dev ` call, no role started. |
| D1 fails without fix | Mutant: the new check removed from `prepare_dev`. `cargo test --test cli -- does_not_call_other_version loop_session_start_refuses` gave 3 failed (the three tests above), assertion `assert_never_called_with_dev`: the log held `dev B1`. With the fix all pass. |
| D1 callers | `prepare_dev` is the one place all callers use (`driver.rs` work and cruise, `session.rs` start, one, answer paths), so the check is shared. |
| D2 same version | `loop_engine_{work,cruise}_closer_commits_after_install` require a `result` that starts with `Commit: ` and none that starts with `Not committed: `. Mutant: `result` written as `Not committed: fixed 0` after a good `_commit`: both failed. |
| D2 other version | `loop_engine_{work,cruise}_closer_does_not_commit_with_other_version_after_install`: program replaced by the logging `blt-loop 0.0.0` script while the closer runs. `result` starts with `Not committed: blt-loop at PATH is version 0.0.0; this engine is version X. Start the run again to use version 0.0.0.`, no `Commit: `, no `_commit` call in the log, main checkout still has uncommitted changes. Mutant: `Not committed: ` changed to `Commit: ` in `worker.rs`: both failed. |
| Gates | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`: pass (cli: 1066 passed, 1 ignored). `grep -rn current_exe src/`: only `src/loop/main.rs:108`. |
| README, macOS, Windows | Unchanged from round 01: macOS behaves as Linux; on Windows a running `.exe` cannot be replaced, so the install fails while an engine runs. Not run here. |

## Contract notes

None.

## Checks run

fmt, clippy -D warnings, full `cargo test`: pass. Mutants were run in the worktree and restored; `git status` shows only the same seven files.

## Disputed

None. The two round 01 points under Disputed stay as in round 01.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b292
Branch: b292-let-a-running-engine-start-roles-after-an-install-replaced-its-program
Fingerprint: HEAD 589cc5e2ebfa3df7d626672c0f68513e21b6ec77 diff f65802b22e82 untracked e69de29bb2d1
Change: d491ff0eea4bd360e649a276428a62463a10285a
Change base: 589cc5e2ebfa3df7d626672c0f68513e21b6ec77
Change tree: 88ba078003598668d241797e8e25f1e46feeaeb0
