# Decision: B263, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Test a retry of this run's own role over its own `in progress` report

- Change: add an integration test in which a role started by this cruise run (at least `lead`) writes its report and decision with an empty Verdict section (`in progress`), then exits with an error; the run starts the same role again with no `in progress` stop, and the issue ends closed. Fix the retry row of the handoff evidence so it says what the test really does. From lead-1.
- Where: `tests/cli.rs` (near `loop_cruise_normal_lead_and_retry_are_not_refused`, `tests/cli.rs:81640`); the fake agent in `tests/cli.rs` may get an option to write the templates before a failure. No change in `src/`.
- Done when: the new test passes; with the mutant `if !(own_run && this_run_owns_role(state, role_key, round)) {` changed to `if true {` in `src/loop/engine.rs` `external_role_in_progress`, the new test fails; the handoff names the test and this mutant result; `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` pass.

## Rejected points

| Point | Reason |
| --- | --- |
| `loop/README.md` and `loop/roles/supervisor.md` do not name the new `in progress` stop | Outside the contract (it asks only for the stop and the `Added:` line). Not a finding; supervisor.md covers it with "any other stop". |
| `wait` on a hand report that never ends has no open stop to change to `again` | Not reproduced; listed under "Not verified" in `audit-lead.md`. A run can be stopped and started again, which gives the stop again. |

## Decided by the person

No contract or scope point needs the person's decision. No contract point changed.

## Sources

- `.blt/docs/26eaa1d522/review/round-01/audit-lead.md` (lead, the only report of this round; `blt-loop status B263` shows no other report)
- `.blt/docs/26eaa1d522/review/round-01/handoff.md`
