# Handoff: B87, round 01

## Summary

`--rounds N` now limits each loop of a run on its own: at most N contract audits for the issue and at most N review rounds in the run. N comes from `--rounds`, else from `"rounds"` of the profile, else 3. `session start ID audit` refuses at the contract audit limit of the run; the `work` header shows both counts in its `Run:` line.

Decision (not in the contract, my choice): the contract audit count stays per issue, as before (notes and `sessions.jsonl`), not per run. Only the limit comes from the run. So a new `work` does not reset the contract audit count; the person's `contract audit: one more audit` note still adds one. The review round count stays per run, as before.

Note on the contract text: before this change `blt-loop` already refused a fourth contract audit (fixed limit 3, from the closed issue with key 46884c). The change makes that limit follow N.

## Changes

- `loop/bin/loop`:
  - `run_limit` (new): `limit` of the run file, else 3. `contract_audit_limit` = `run_limit` + number of `one more audit` notes. The `go to dev` check uses `run_limit` in place of 3.
  - loop file check (`LOOP_FILTER`): profile key `"rounds"` allowed; a value that is not a whole number from 1 to 9999 is a problem `supervisor.profiles.NAME.rounds: not a whole number from 1 to 9999`.
  - `choose_roles` reads `PROFILE_ROUNDS` of the chosen profile; `work` uses `--rounds`, else `PROFILE_ROUNDS`, else 3, for a new run.
  - `work` header: `Run:   new; contract audits: C of L, review rounds: R of N` (and the same after `attached to the run started ...;`). The old `Contract audits: C of L` line is removed (now in `Run:`).
  - `config --show` and `config`: profile line `Profile NAME[ (default)], rounds: N` (3 with no key).
  - `status`: `audits: C of L` uses the limit of the last run of the issue (`state_dir`), else 3.
  - `work` help: N limits contract audits and review rounds, each on its own; default `"rounds"` of the profile, else 3.
- `loop/README.md`: supervisor section and `session start` text: N in place of 3; the line "Contract audits do not count toward `--rounds`" is replaced by a `--rounds N` item (each loop on its own, profile `"rounds"`, header example); `"rounds"` in the loop file example and rules.
- `loop/roles/supervisor.md`: step 2 uses N (limit in the `Run:` line); "Contract audits do not count toward the `--rounds` limit." changed to "`--rounds` limits contract audits and review rounds, each on its own."
- `loop/roles/config.md`: `rounds` key rule; step 4 asks for `rounds`.
- `tests/cli.rs`: new test `loop_rounds_limits_each_loop`; header, profile line and supervisor text updated in existing tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. limit from `--rounds` | `tests/cli.rs:13213` `work --rounds 1` with profile `"rounds": 2` → `Run:   new; contract audits: 0 of 1, review rounds: 0 of 1` |
| 1. limit from profile `"rounds"` | `tests/cli.rs:13159` → `contract audits: 0 of 2, review rounds: 0 of 2` |
| 1. default 3 | `tests/cli.rs:12317` and others: `Run:   new; contract audits: 0 of 3, review rounds: 0 of 3` |
| 1. configurator sets `"rounds"`, `config --show` shows it | `loop/roles/config.md` rule and step 4 (text, not tested by run); `tests/cli.rs:13149` `config --show` → `Profile mixed (default), rounds: 2`, `Profile lone, rounds: 3`; invalid values 0, 1.5, "3", 10000 → `tests/cli.rs:13232`; 9999 valid (assert no `profiles.e.` problem) |
| 1. no second limit for one loop | one `limit` value in the run file; no new flag or key (code read) |
| 1. contract audits: at limit the supervisor asks the person | `loop/roles/supervisor.md` step 2 (text); `tests/cli.rs:12468` checks the new line in the supervisor instructions |
| 1. review rounds at most N | `tests/cli.rs:12294` `loop_work_keeps_its_run_and_round_limit` (unchanged behaviour, passes) |
| 2. refuse `session start ID audit` at limit | `tests/cli.rs:13186` third audit with limit 2 → `B? reached the limit of 2 contract audits; a new audit needs the person's answer.` |
| 2. `contract audit: one more audit` allows one more | `tests/cli.rs:13201` header `contract audits: 2 of 3`; next `session start ID audit` → `Started: 00-contract-audit `; old test `loop_contract_audit_limit_and_person_answer` (limit 3, 4) passes |
| 3. header shows both counts | `tests/cli.rs:13159`, `13201`, `12307` (`; contract audits: 0 of 1, review rounds: 1 of 1` when attached) |
| 4. README, supervisor, configurator, `work` help | `git diff main -- loop/README.md loop/roles/supervisor.md loop/roles/config.md loop/bin/loop`; `grep -rn "do not count toward" loop` → no result |
| 5. Basic English | not verified by a tool; text reviewed by hand |

## Contract notes

None (no `Contract notes:` in the header).

## Checks run

- `cargo fmt --all -- --check` → exit 0
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0
- `cargo test --locked` → 11 + 211 passed, 0 failed
- `cargo +1.89 test --locked` → 11 + 211 passed, 0 failed

## Disputed

- Contract item 1 says "One limit for each loop of a run, with its own count". I read "its own count" as: contract audits and review rounds are counted apart. I kept the contract audit count per issue (as before), not per run. If the person wants it per run (a new `work` starts at 0 contract audits), that is a small change.
- The first paragraph of the contract says "nothing in `blt-loop` makes it hold". This was not true on `main`: `session start` already refused a fourth contract audit. Item 2 is done by making that limit follow N.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b87
Branch: b87-let-rounds-limit-contract-audits-too
Fingerprint: HEAD a5e04be7fedf3fb31d175f903d6998f71162626b diff e44abdf98af7 untracked e69de29bb2d1
