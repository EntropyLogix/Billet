# Handoff: B105, round 01

## Summary

When `blt-loop work` meets a running supervisor run with no running role sessions that has reached its review round limit with the developer next, or its contract audit limit with a contract audit next, it marks that run `stopped`, starts a new run with `--profile` and `--rounds` if given, and reports the stopped run in the `Run:` header block. In every other case it attaches as before.

## Changes

- `loop/bin/loop:6634-6694` (`contract_audit_is_next`, `work_limit_stop`): detect when the next step is a contract audit or when the developer is next at the review round limit, or a contract audit is next at the contract audit limit.
- `loop/bin/loop:6696-6763` (`role_work`): stop an idle running run when `work_limit_stop` matches, record `stopped_run` and `stopped_reason`, start a new run with the requested `--profile` and `--rounds`, and print `       run started <time> stopped at its limit of <N> <review rounds|contract audits>` under `Run:   new; ...`.
- `tests/cli.rs:12714-12756` (`loop_work_keeps_its_run_and_round_limit`): check attaching at the review round limit while in `review` before `rework`, then keep the `session start` refusal and plain `new` run check.
- `tests/cli.rs:12760-13004` (`loop_work_starts_a_new_run_at_its_limit`): test attaching while review rounds or contract audits remain, attaching at either limit when another role or `dev` after contract audit is next, and starting a new run with `--profile` and `--rounds` when at either limit with `dev` or contract audit next.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Review round limit with developer next stops old run, starts new run with `--profile` and `--rounds`, prints `Run:   new` and stopped run line | `tests/cli.rs:12827-12852` (`loop_work_starts_a_new_run_at_its_limit` — asserts `Run:   new; contract audits: 0 of 4, review rounds: 0 of 4`, `run started {old_started} stopped at its limit of 1 review rounds`, `Profile: other (`, and `session start ... dev` succeeds) |
| Contract audit limit with contract audit next stops old run and starts new run with `--profile` and `--rounds` | `tests/cli.rs:12919-12941` (`loop_work_starts_a_new_run_at_its_limit` — asserts `Run:   new; contract audits: 2 of 5, review rounds: 0 of 5`, `run started {old_ca_started} stopped at its limit of 2 contract audits`, `Profile: other (`, and `session start ... audit` succeeds) |
| Run with remaining review rounds or contract audits attaches as before | `tests/cli.rs:12786-12801`, `tests/cli.rs:12854-12887` (`loop_work_starts_a_new_run_at_its_limit` — asserts `Run:   attached to the run started ...` at `1 of 2` review rounds and `1 of 2` contract audits) |
| Run at limit attaches when next step is not developer / not contract audit | `tests/cli.rs:12720-12726`, `tests/cli.rs:12803-12825`, `tests/cli.rs:12889-13003` (attaches in `review` at `1 of 1` and `2 of 2`, with `designer first` at `2 of 2`, claimed by `contract-auditor` with `changes needed` at `2 of 2`, `no findings` at `1 of 1`, and `go to dev` at `1 of 1`) |
| README gates pass | `sh -n loop/bin/loop` (exit 0), `cargo fmt --all -- --check` (exit 0), `cargo clippy --locked --all-targets -- -D warnings` (exit 0), `cargo test --locked` (exit 0: `src/lib.rs` 13 passed, `tests/cli.rs` 332 passed) |

## Contract notes

None.

## Checks run

- `sh -n /config/workspace/Billet-b105/loop/bin/loop` — exited 0
- `cargo fmt --all -- --check` — exited 0
- `cargo clippy --locked --all-targets -- -D warnings` — exited 0
- `cargo test --locked` — exited 0 (`src/lib.rs`: 13 passed, 0 failed; `src/main.rs`: 0 tests; `tests/cli.rs`: 332 passed, 0 failed; doc-tests: 0 tests)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b105
Branch: b105-start-a-new-run-when-work-meets-a-run-at-its-round-limit
Fingerprint: HEAD bccdcd363b406a9878f31f1783b641a50d4a56c1 diff 78355fb84edb untracked e69de29bb2d1
