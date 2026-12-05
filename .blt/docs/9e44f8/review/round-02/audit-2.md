# Audit: B87, round 02 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B87 --extra 2` printed `Code:  matches the handoff (HEAD a5e04be7fedf3fb31d175f903d6998f71162626b diff 198d1c01ebb5 untracked e69de29bb2d1)`. Worktree `/config/workspace/Billet-b87`, branch `b87-let-rounds-limit-contract-audits-too`, base `a5e04be` (`git merge-base HEAD main`). Changes are not committed: `loop/README.md`, `loop/bin/loop`, `loop/roles/config.md`, `loop/roles/supervisor.md`, `tests/cli.rs`. Mutants and probes ran in a copy in a temporary directory with its own `target` (the copied `target` kept the worktree's `CARGO_MANIFEST_DIR`, so the copy was built again; the test binary was checked to hold the copy's path). `cmp` of the worktree `loop/bin/loop` with the saved copy after the mutants: equal.

## Findings

### 2-1 (P2) No test for `"rounds"` of a profile chosen with `--profile NAME`

- Where: `loop/bin/loop:2949` (`PROFILE_ROUNDS`, `.supervisor.profiles[$name].rounds`); `tests/cli.rs` `loop_rounds_limits_each_loop`.
- Problem: contract item 1 takes N from `"rounds"` in the profile of the run, and `--profile NAME` chooses that profile. The test makes profile `other` with `"rounds": 1e1` but only checks it in `config --show`; no `work --profile other` runs. Mutant: `.supervisor.profiles[$name].rounds` → `.supervisor.profiles[.supervisor.default].rounds` (the default profile's limit for every run): `cargo test --test cli loop_rounds_limits_each_loop` passes. The product code is right today: probe `work ID --profile other` with `mixed` `2.0` (default) and `other` `1e1` → `Run:   new; contract audits: 0 of 10, review rounds: 0 of 10`.
- Reproduce: in a copy, apply the mutant above to `loop/bin/loop`, rebuild, run `cargo test --locked -q --test cli loop_rounds_limits_each_loop` → `1 passed`.
- Expected: a test where `work ID --profile NAME` (NAME not the default, with its own `"rounds"`) shows `contract audits: 0 of L, review rounds: 0 of L` with L of that profile, and fails with the mutant.

### 2-2 (P3) No test that a `session one` run keeps the limit of an earlier `work --rounds N` run

- Where: `loop/bin/loop:2963` (`new_run`: `[ "$1" = work ] || audits=$(run_limit)`); `tests/cli.rs:13281` `loop_status_audit_limit_ignores_one_runs`.
- Problem: D3 says `status` shows "the limit of the last `work` run, else 3". The test has no `work` run before the `one` runs, so it checks only the "else 3" case. Mutant: `audits=$(run_limit)` → `audits=3` for a `one` run: `cargo test --test cli loop_status_audit_limit` passes. The product code is right today: probe `work ID --rounds 5`, `session stop ID`, `session one ID audit`, note `contract audit: changes needed` → `status` shows `  audits: 1 of 5`.
- Reproduce: in a copy, apply the mutant, rebuild, run `cargo test --locked -q --test cli loop_status_audit_limit` → `1 passed`.
- Expected: a test with `work ID --rounds N` (N not 3), then a `session one ID audit`, where `status` shows `audits: 1 of N`, and which fails with the mutant.

### 2-3 (P3) No test for a run file without `audits=` (run started before this change)

- Where: `loop/bin/loop:414` (`run_limit`: `[ "$(value "${RUN_FILE:-}" kind)" != one ]`).
- Problem: the handoff names this case ("for an older run file without it, reads `limit=` only when the kind is not `one`"), but no test has a run file without `audits=`. Mutant: drop the `kind != one` condition (an old `one` run file then gives limit 1): `cargo test --locked -q --test cli loop_` → `122 passed`.
- Reproduce: in a copy, delete ` && [ "$(value "${RUN_FILE:-}" kind)" != one ]` from `loop/bin/loop:414`, rebuild, run `cargo test --locked -q --test cli loop_` → all pass.
- Expected: a test that writes a run file without `audits=` (one of kind `work` with `limit=N`, one of kind `one` with `limit=1`) and checks `status` or the `work` header: N for `work`, 3 for `one`; it fails with the mutant.

## Verified claims

Gates (in the worktree, command run): `cargo fmt --all -- --check` → exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` → exit 0, no output; `cargo test --locked -q` → 11 passed, 212 passed, 0 failed.

Previous decision:

- D1 (2.0 and 1e1): done. `loop/bin/loop:2949` applies `floor`, `PROFILES_FILTER` prints `\($p.rounds // 3 | floor)` (diff read). `tests/cli.rs:13142-13153` assert `rounds: 2`, `rounds: 10`, `Problems: none`; the `clean` closure asserts empty stderr. Mutants (rerun by me in the copy): no `floor` in `PROFILE_ROUNDS` → fails at `tests/cli.rs:13158`; no `floor` in `config --show` → fails at `:13149`. Check line `:2804` refuses `0`, `1.5`, `"3"`, `10000`, accepts `9999` (test end, passes).
- D2 (`go to dev` with N = 2): done. Mutant `"$(run_limit)"` → `3` in the `go to dev` check (`loop/bin/loop:3473`) → test fails (`tests/cli.rs:7521`, no refusal).
- D3 (`status` ignores `limit=1` of a `one` run): done for the "else 3" case. `role_status` calls `state_dir` (`loop/bin/loop:2708`); mutant "`one` run writes its own limit" → fails at `tests/cli.rs:13308`. The "last `work` run" case: see 2-2.
- D4: `loop/roles/supervisor.md:48-50` read: "N is the contract audit limit in the `Run:` line". One number. Done.

Contract:

- Item 1 (one limit, from `--rounds`, else profile `"rounds"`, else 3): code read (`role_work`, `limit=` empty, then `${PROFILE_ROUNDS:-3}`). Mutant "profile ignored" (`limit=3`) → fails at `tests/cli.rs:13191`. `--rounds 1` over profile `2.0` → test "Flag rounds" checks `0 of 1`. Profile chosen with `--profile`: probe right, test missing (2-1). Configurator: `loop/roles/config.md` lists `rounds` and asks for it in step 4; `config --show` prints `rounds:` (tests changed, pass).
- Item 2 (refusal at the limit, `one more audit` lets one more start): `session_start` uses `contract_audit_limit` = `run_limit` + notes. Mutant "drop `+ extra_n`" → fails at `tests/cli.rs:13448`. `loop_rounds_limits_each_loop` checks refusal at 2 and start after `one more audit`.
- Item 3 (header shows both counts): changed assertions in 6 tests; probe also shows the attached-run header `contract audits: 0 of 10, review rounds: 0 of 10`. Text point, no mutant.
- Item 4 (README, supervisor, configurator, `work` help): diff read. `grep -rni 'third\|3 contract\|contract audits do not\|at most 3\|rounds of this run' loop/ src/` → no old text left in `loop/` or `src/`. Text point, no mutant.
- Item 5 (Basic English): changed lines in the four files read; short and with one meaning. No finding.

Points without mutants: items 3, 4, 5 and D4 are text; the attached-run header and `--profile` are checked by a probe.

## Not verified

- `cargo +1.89 test --locked` was not run (the handoff did not run it either). Running it would confirm the minimum Rust version.
- `work --rounds 10000` is taken (probe: exit 0), while a profile `"rounds"` must be at most 9999. The `--rounds` check is from `main` and the contract names no upper bound for the flag; a decision on the same bound for both would settle it.
