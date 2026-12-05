# Decision: B87, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Test `"rounds"` of a profile chosen with `--profile NAME` (2-1)

- Change: add a test where `work ID --profile NAME` (NAME is not the default profile and has its own `"rounds"`, other than the default profile's) shows `Run:   new; contract audits: 0 of L, review rounds: 0 of L` with L of NAME.
- Where: `tests/cli.rs` (for example `loop_rounds_limits_each_loop`, profile `other` with `1e1`); code `loop/bin/loop:2949` (`PROFILE_ROUNDS`).
- Done when: the test passes, and the mutant `.supervisor.profiles[$name].rounds` → `.supervisor.profiles[.supervisor.default].rounds` fails it.

### D2 (P3) Test that a `session one` run keeps the limit of the last `work` run (2-2)

- Change: add a test with `work ID --rounds N` (N not 3), then a `session one ID audit` with `contract audit: changes needed`, where `status` shows `  audits: 1 of N`.
- Where: `tests/cli.rs` (for example `loop_status_audit_limit_ignores_one_runs`); code `loop/bin/loop:2963` (`new_run`).
- Done when: the test passes, and the mutant `audits=$(run_limit)` → `audits=3` in `new_run` fails it.

### D3 (P3) Test a run file without `audits=` (2-3)

- Change: add a test with a run file that has no `audits=` line: kind `work` with `limit=N` gives N; kind `one` with `limit=1` gives 3. Check it in `status` or the `work` header.
- Where: `tests/cli.rs`; code `loop/bin/loop:414` (`run_limit`).
- Done when: the test passes, and the mutant that drops ` && [ "$(value "${RUN_FILE:-}" kind)" != one ]` from `run_limit` fails it.

## Rejected points

| Point | Reason |
| --- | --- |
| Report 2 "Not verified": `work --rounds 10000` is taken, profile `"rounds"` at most 9999 | The `--rounds` check is from `main` (`loop/bin/loop:3800-3802`) and the contract gives no upper bound for the flag. Out of scope; no change. |
| `cargo +1.89 test --locked` not run | Not a gate in AGENTS.md; no finding. |

## Decided by the person

No contract point changed; the person was not asked in this round.

## Sources

- `.blt/docs/9e44f8/review/round-02/handoff.md`
- `.blt/docs/9e44f8/review/round-02/audit-2.md`: 2-1 accepted (D1), 2-2 accepted (D2), 2-3 accepted (D3)
- `.blt/docs/9e44f8/review/round-02/audit-lead.md`: no new findings; all 3 findings of report 2 reproduced with mutants
