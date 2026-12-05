# Handoff: B87, round 03

## Summary

Fixes D1–D3 of `round-02/decision.md`. Only tests change: three new checks in `tests/cli.rs`. No change in `loop/bin/loop` or in the documents in this round.

## Changes

- `tests/cli.rs` `loop_rounds_limits_each_loop`: new issue `Named profile rounds`; `work ID --profile other` (profile `other` has `"rounds": 1e1`, the default profile `mixed` has `2.0`).
- `tests/cli.rs` `loop_status_audit_limit_ignores_one_runs`: new issue `Kept limit`; `work ID --rounds 5`, `session stop ID`, then `session one ID audit` with `contract audit: changes needed`.
- `tests/cli.rs` new test `loop_run_file_without_audits_key`: after a `session one ID audit`, the test takes the `audits=` line out of the run file and sets `kind=` and `limit=`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 `"rounds"` of a profile chosen with `--profile NAME` | `tests/cli.rs:13233-13240`: `work ID --profile other` gives `Run:   new; contract audits: 0 of 10, review rounds: 0 of 10` and `Profile: other (`, with empty stderr (`clean`). Passes. Mutant `.supervisor.profiles[$name].rounds` → `.supervisor.profiles[.supervisor.default].rounds` (`loop/bin/loop:2949`): test fails at `tests/cli.rs:13235` (this assertion). |
| D2 a `session one` run keeps the limit of the last `work` run | `tests/cli.rs:13327-13358`: `work ID --rounds 5` (header `0 of 5, ... 0 of 5`), `session stop ID`, `session one ID audit`, report `changes needed`, note `contract audit: changes needed`; `status` has `  audits: 1 of 5` (`:13358`). Passes. Mutant `audits=$(run_limit)` → `audits=3` in `new_run` (`loop/bin/loop:2963`): test fails at `tests/cli.rs:13358`. |
| D3 run file without `audits=` | `tests/cli.rs:13363` `loop_run_file_without_audits_key`: run file without `audits=`, with `kind=one`, `limit=1` → `status` has `  audits: 1 of 3` (`:13415`); with `kind=work`, `limit=4` → `  audits: 1 of 4` (`:13418`). Passes. Mutant that drops ` && [ "$(value "${RUN_FILE:-}" kind)" != one ]` from `run_limit` (`loop/bin/loop:414`): test fails at `tests/cli.rs:13415`. |
| Contract 1–5 and round-01/02 items | Not changed in this round; their tests still pass (full suite below). |

## Contract notes

None (no `Contract notes:` in the header).

## Checks run

In `/config/workspace/Billet-b87`, after the last change:

- `cargo fmt --all -- --check` → exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings` → exit 0, no output.
- `cargo test --locked -q` → 11 passed and 213 passed, 0 failed; exit 0.
- Mutants (each with `sed` on `loop/bin/loop`, file restored from a saved copy after each; `cmp` with the copy → equal; copy deleted): 3 mutants above, each caught by the named assertion.

## Disputed

None. The points the lead rejected in round 02 are not raised again.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b87
Branch: b87-let-rounds-limit-contract-audits-too
Fingerprint: HEAD a5e04be7fedf3fb31d175f903d6998f71162626b diff aea65a8142e7 untracked e69de29bb2d1
