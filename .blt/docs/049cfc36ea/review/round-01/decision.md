# Decision: B304, round 01

## Verdict

accepted

## Changes

| ID | Place | Exact change | Proof it is done |
| --- | --- | --- | --- |
| D1 | `src/loop/engine/driver.rs:752` | Hold the test engine at `BLT_LOOP_TEST_LAUNCH_GATE` before each role launch, then keep the existing `program_changed` check before `launch_engine_role`. | The diff and code read show the gate call followed by the unchanged check. The Mac diagnostic and 5-run logs show the old race and the fixed result. |
| D2 | `tests/cli.rs:89188` and callers at `89261`, `89306` | Use `run_held_at_launch` to wait for the `ready` marker, make the replacement while the engine is held, assert no call, and open the gate. | `cargo test --locked --quiet --test cli loop_engine_` passed with 114 tests. The changed and missing-program assertions remain in the file. |
| D3 | `src/loop/navigate/talk.rs:3307` | Build the day-file path with `dir.join("talks").join(...)`. | The Windows failure log shows the old separator mismatch and the Windows 40-test log shows the fixed test passing. |
| D4 | Gates and scope | Preserve all assertions and pass the repository gates. | `cargo fmt --all -- --check`, clippy with `-D warnings`, and `cargo test --locked --quiet` all exited 0. |

## Rejected points

| Point | Reason |
| --- | --- |
| Contract or scope expansion | Rejected because the issue contract is fully covered by D1-D4 and no additional behavior is required. |
| Package gate | Rejected because no packaging file or packaging behavior changed. |

## Decided by the person

No contract or scope point needs a decision. The contract is not changed.

## Sources

- `.blt/docs/049cfc36ea/review/round-01/handoff.md`
- `.blt/docs/049cfc36ea/review/round-01/audit-lead.md`
- `tmp/remote/billet-mac-20261224-201010.log`
- `tmp/remote/billet-mac-20261224-201615.log`
- `tmp/remote/billet-win-20261224-202610.log`
- `tmp/remote/billet-win-20261224-202653.log`
