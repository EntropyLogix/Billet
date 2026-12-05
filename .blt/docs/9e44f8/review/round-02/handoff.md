# Handoff: B87, round 02

## Summary

Fixes D1–D4 of `round-01/decision.md`. A profile `"rounds"` written as `2.0` or `1e1` now gives a plain whole number (2, 10) in the run file, the `work` header and `config --show`. `status` takes the contract audit limit of the last `work` run, not the `limit=1` of a `session one` run. A new test covers the `go to dev` check with N = 2. Supervisor step 2 names one number.

## Changes

- `loop/bin/loop:2949` (`PROFILE_ROUNDS`): `jq` applies `floor` to the value, so `2.0` → `2`, `1e1` → `10`. The check at `:2804` already refuses values that are not whole numbers.
- `loop/bin/loop:2853` (`PROFILES_FILTER`): `config --show` prints `rounds: \($p.rounds // 3 | floor)`.
- `loop/bin/loop:2960` (`new_run`): the run file gets a new key `audits=` (the contract audit limit). A `work` run writes its own limit; a `one` run keeps the limit of the run before it (`run_limit`), else 3.
- `loop/bin/loop:412` (`run_limit`): reads `audits=`; for an older run file without it, reads `limit=` only when the kind is not `one`; else 3.
- `loop/bin/loop:3830` (`work` header): review rounds limit read from `limit=` of the run file (it was `run_limit`).
- `loop/roles/supervisor.md:48-50`: "N is the contract audit limit in the `Run:` line".
- `tests/cli.rs`: `loop_rounds_limits_each_loop` changed (values `2.0` and `1e1`, empty stderr, `go to dev` with `--rounds 2`); new test `loop_status_audit_limit_ignores_one_runs`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 `2.0` and `1e1` give whole numbers | `tests/cli.rs:13142`, `:13145` write `"rounds": 1e1` (profile `other`) and `"rounds": 2.0` (profile `mixed`); `:13149-13153` assert `config --show` has `Profile mixed (default), rounds: 2`, `Profile other, rounds: 10`, `Problems: none`; `work` header `Run:   new; contract audits: 0 of 2, review rounds: 0 of 2` with empty stderr (`clean` closure, `:13159`); every `session start ID audit` in the test also has empty stderr; the third audit is refused with `reached the limit of 2 contract audits`. Passes. Mutant: `PROFILE_ROUNDS` back to `.rounds // ""` → test fails at `:13158` (stderr not empty). Mutant: `config --show` without `floor` → fails at `:13149`. |
| D2 `go to dev` with N other than 3 | `tests/cli.rs` `loop_rounds_limits_each_loop`, issue `Go to dev`: `work --rounds 2`, 2 audits with `changes needed`, notes `contract audit: one more audit` then `contract audit: go to dev`, then `session start ID audit` refused with `reached the limit of 3 contract audits` (`:13252`). Passes. Mutant `"$(run_limit)"` → `3` on `loop/bin/loop:3473`: test fails (no refusal). |
| D3 `status` does not use the limit of a `one` run | `tests/cli.rs:13281` `loop_status_audit_limit_ignores_one_runs`: loop file with `"invoke": "session"`, `session one ID audit` twice, each with `contract-audit.md` and `contract audit: changes needed`; `status` → `  audits: 1 of 3`, then `  audits: 2 of 3` (`:13309`); `work` → `Run:   new; contract audits: 2 of 3, review rounds: 0 of 3` (`:13315`). Passes. Mutant: `new_run` writes `audits=$2` for a `one` run too → fails at `:13308` (`1 of 1`). |
| D4 one number in supervisor step 2 | `loop/roles/supervisor.md:49-50` read: "N is the contract audit limit in the `Run:` line". `grep -rn 'limit in the .Run' tests/ src/ loop/` → only this line; no test checks it. |
| Contract 1–5 (round 01) | Not changed in this round except as above; the round 01 tests still pass (full suite below). |

## Contract notes

None (no `Contract notes:` in the header).

## Checks run

In `/config/workspace/Billet-b87`, after the last change:

- `cargo fmt --all -- --check` → exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings` → exit 0, no output.
- `cargo test --locked -q` → 11 passed and 212 passed, 0 failed.
- Mutants (each in place on a copy of `loop/bin/loop`, file restored after; `cmp` with the saved copy → equal): 4 mutants above, each caught.
- Not run: `cargo +1.89 test --locked`.

## Disputed

None. The two points the lead rejected in round 01 are not raised again.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b87
Branch: b87-let-rounds-limit-contract-audits-too
Fingerprint: HEAD a5e04be7fedf3fb31d175f903d6998f71162626b diff 198d1c01ebb5 untracked e69de29bb2d1
