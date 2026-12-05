# Audit: B87, round 01 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B87 --extra 2` printed `Code: matches the handoff (HEAD a5e04be7fedf3fb31d175f903d6998f71162626b diff e44abdf98af7 untracked e69de29bb2d1)`. I read the work as `git diff a5e04be` in `/config/workspace/Billet-b87` (`loop/bin/loop`, `loop/README.md`, `loop/roles/supervisor.md`, `loop/roles/config.md`, `tests/cli.rs`). Probes and mutants ran in a copy in `/tmp/tmp.EgRBgtnhpH/b87`.

## Findings

### 2-1 (P1) A profile "rounds" written as 2.0 or 1e1 passes the check and turns off both limits

- Where: `loop/bin/loop:2803` (check: `.rounds != (.rounds | floor)`), `loop/bin/loop:2948` (`PROFILE_ROUNDS=$(jq -r ... .rounds // "")`), `loop/bin/loop:419`, `loop/bin/loop:3469`, `loop/bin/loop:3369`.
- Problem: jq 1.7 (installed here) prints a number as it was written: `echo '{"r":2.0}' | jq -r .r` → `2.0`, and `1e1` → `1E+1`. The check accepts these values because they are whole numbers. Then `limit=2.0` goes into the run file. `contract_audit_limit` fails with `arithmetic expression: expecting EOF: "2.0 + extra_n"` and prints nothing, so the header is `Run:   new; contract audits: 0 of , review rounds: 0 of 2.0`. `[ "$ca_count" -ge "" ]` and `[ "$(run_rounds)" -ge "2.0" ]` are errors, which count as false, so `session start ID audit` and `session start ID dev` never refuse: no limit holds, and nothing tells the person.
- Reproduce (probe test in the copy): loop file from `mixed_loop_file` with `"mixed": {"rounds": 2.0, ...`; `config --show` → `Problems: none` and `Profile mixed (default), rounds: 2.0`; `work B1` → exit 0, header `Run:   new; contract audits: 0 of , review rounds: 0 of 2.0`, stderr `loop: 419: arithmetic expression: expecting EOF: "2.0 + extra_n"`; `session start B1 audit` → exit 0, `Started: 00-contract-audit`, same error on stderr.
- Expected: every value that passes the check gives a plain whole number limit (for example `2.0` → 2), or the check refuses values that are not written as plain integers. The header shows `contract audits: 0 of 2, review rounds: 0 of 2`, and both limits hold. A test covers such a value.

### 2-2 (P2) No test catches the "go to dev" check with N other than 3

- Where: `loop/bin/loop:3469` (`[ "$ca_count" -ge "$(run_limit)" ] && [ "$(contract_audit_decision)" = 'go to dev' ]`); tests `tests/cli.rs:13140` and `loop_contract_audit_limit_and_person_answer`.
- Problem: the handoff says "The `go to dev` check uses `run_limit` in place of 3". The mutant that puts back the fixed `3` passes all 121 `loop_` tests. Only the old test reaches this check, and it uses N = 3.
- Reproduce: in a copy, change line 3469 to `[ "$ca_count" -ge 3 ] && [ "$(contract_audit_decision)" = "go to dev" ]`; `cargo test --locked -q --test cli loop_` → `121 passed; 0 failed`.
- Expected: a test with N other than 3 (for example `--rounds 2`: 2 audits, `contract audit: one more audit`, then `contract audit: go to dev`) shows that `session start ID audit` refuses, and the mutant fails it.

### 2-3 (P3) `status` takes the limit of a `session one` run as the contract audit limit

- Where: `loop/bin/loop:2707` (`state_dir` added to `role_status`), `loop/bin/loop:3511` (`new_run one 1`).
- Problem: `session one` writes `limit=1` to the run file. That 1 is not a `--rounds` value, but `status` now uses it, so it shows a count over its limit. On `main` this line showed `of 3`. The next `work` shows `contract audits: 2 of 3`, so `status` and `work` give different limits for the same issue.
- Reproduce (probe test in the copy): loop file `{"invoke": "session", ...}`; `session one B1 audit` twice, each time with a `contract audit: changes needed` note and `contract-audit.md`; `status B1` → `  audits: 1 of 1`, then `  audits: 2 of 1`; `work B1` → `Run:   new; contract audits: 2 of 3, review rounds: 0 of 3`.
- Expected: `status` uses the limit of the last `work` run only (else 3), or the same limit that `work` will show; never the limit of a `one` run.

### 2-4 (P3) "the limit in the `Run:` line" has two meanings

- Where: `loop/roles/supervisor.md:49` (`N is the limit in the `Run:` line`).
- Problem: the `Run:` line has two limits: `contract audits: C of L, review rounds: R of N`. After `contract audit: one more audit`, L is N + 1 (`tests/cli.rs:13201`: `contract audits: 2 of 3, review rounds: 0 of 2`). The text does not say which number is N. AGENTS.md asks for one meaning.
- Reproduce: read the line, and the header at `tests/cli.rs:13201`.
- Expected: the text names one number, for example "N is the contract audit limit in the `Run:` line".

## Verified claims

Gates (I ran them in the worktree): `cargo fmt --all -- --check` → exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` → exit 0, no output; `cargo test --locked -q` → 11 + 211 passed, 0 failed. I did not run `cargo +1.89`.

- 1, limit from `--rounds`, profile, default 3: `tests/cli.rs:13213`, `13159`, and the default headers pass; code `loop/bin/loop:3820` read. Mutant M2 (`limit=${PROFILE_ROUNDS:-3}` → `limit=3`): caught by `loop_rounds_limits_each_loop`. A float value breaks this (2-1).
- 1, configurator: `loop/roles/config.md` rule and step 4 read; `config --show` profile line: assertion at `tests/cli.rs:13149` read, passes. Check of bad values: assertions for 0, 1.5, "3", 10000 and 9999 read. Mutant M5 (drop `or .rounds > 9999`): caught.
- 1, no second limit for one loop: code read; one `limit` in the run file, no new flag or key.
- 1, supervisor asks at the limit: `loop/roles/supervisor.md` step 2 read (text; see 2-4).
- 1, review rounds at most N: `loop/bin/loop:3369` not changed; `loop_work_keeps_its_run_and_round_limit` passes. Mutant M6 (header review limit fixed to 3): caught by 2 tests.
- 2, refuse at the limit: assertion at `tests/cli.rs:13186` read, passes. Mutant M1 (`contract_audit_limit` back to `3 + extra_n`): caught by 2 tests. The `go to dev` part has no test (2-2, mutant M3 not caught).
- 2, `one more audit` allows one more: `tests/cli.rs:13201` and the old test pass.
- 3, header shows both counts: assertions at `tests/cli.rs:13159`, `13201`, `13213` read, pass. `status` count: mutant M4 (drop `state_dir` in `role_status`): caught. The `one` run case is wrong (2-3).
- 4, documents and help: diff read; `grep -rn 'do not count toward' loop src README.md site` → no result. `work` help text read.
- 5, Basic English: changed text read by hand; one unclear phrase (2-4). Text points need no mutant.
- Handoff decision (count per issue, limit per run) and the claim that `main` already refused a fourth audit: code read (`contract_audit_count` uses notes and `sessions.jsonl`; on `main` `contract_audit_limit` was `3 + extra_n`). True as described.

## Not verified

- Whether the person wants the contract audit count per run, not per issue (handoff "Disputed"). The contract says "with its own count" and the header example; both readings fit. The person or the lead decides.
- A count over a smaller new limit: after 3 audits, `work --rounds 2` should show `contract audits: 3 of 2` and refuse audits. Not run; code reading says so.
- `cargo +1.89 test --locked`: not run.
