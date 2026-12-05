# Audit: B87, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B87` printed `Code: matches the handoff (HEAD a5e04be7fedf3fb31d175f903d6998f71162626b diff e44abdf98af7 untracked e69de29bb2d1)`. I read the work as `git diff a5e04be` in `/config/workspace/Billet-b87` (`loop/bin/loop`, `loop/README.md`, `loop/roles/supervisor.md`, `loop/roles/config.md`, `tests/cli.rs`). Probes and mutants ran in a copy in a temporary directory outside the repository, now deleted.

## Findings

No new findings. I reproduced all 4 findings of report 2; see `decision.md`:

- 2-1: probe test with `"rounds": 2.0` in profile `mixed`: `config --show` → `Profile mixed (default), rounds: 2.0`, `Problems: none`; `work B1` → exit 0, `Run:   new; contract audits: 0 of , review rounds: 0 of 2.0`, stderr `loop: 419: arithmetic expression: expecting EOF: "2.0 + extra_n"`; `session start B1 audit` → exit 0, `Started: 00-contract-audit`, stderr `3469: [: Illegal number: 2.0`. jq 1.7: `echo '{"r":2.0}' | jq -r .r` → `2.0`; `.r != (.r|floor)` → `false`.
- 2-2: mutant: `loop/bin/loop:3469` `"$(run_limit)"` → `3`; `cargo test --locked -q --test cli loop_` → `121 passed; 0 failed`. Not caught.
- 2-3: probe test with `solo_loop_file` and `"invoke": "session"`: `session one B1 audit` twice, each with `contract-audit.md` `changes needed` and the note; `status B1` → `  audits: 1 of 1`, then `  audits: 2 of 1`; `work B1` → `Run:   new; contract audits: 2 of 3, review rounds: 0 of 3`.
- 2-4: `loop/roles/supervisor.md:49` read: "N is the limit in the `Run:` line"; the `Run:` line has two limits, and after `one more audit` they differ (`tests/cli.rs` assertion `; contract audits: 2 of 3, review rounds: 0 of 2`).

## Verified claims

Gates (run in the worktree): `cargo fmt --all -- --check` → exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` → exit 0; `cargo test --locked -q` → 11 + 211 passed, 0 failed. `cargo +1.89` not run.

- 1, limit from `--rounds`, profile `"rounds"`, default 3: code read (`loop/bin/loop:3787`, `3820`, `run_limit` at `412`); assertions in `loop_rounds_limits_each_loop` read and pass. Mutants for these points: report 2 (M1, M2, M6, caught); I did not repeat them. A float value breaks them (2-1).
- 1, configurator and `config --show`: `loop/roles/config.md` diff read (rule and step 4); `PROFILES_FILTER` line read; test assertion `Profile mixed (default), rounds: 2` passes. Check of 0, 1.5, "3", 10000, 9999 read in the test.
- 1, no second limit for one loop: code read; one `limit` in the run file; no new flag or key.
- 1, supervisor asks at the limit: `loop/roles/supervisor.md` diff read (text; 2-4).
- 1, review rounds at most N: `loop/bin/loop:3369` not changed; passes.
- 2, refusal at the limit and `one more audit`: code `loop/bin/loop:3466` read; test passes. `go to dev` part: mutant not caught (2-2).
- 3, header shows both counts: code `loop/bin/loop:3826` read; old `Contract audits:` line removed; `grep -rn 'Contract audits:' loop src README.md site` → no result.
- 4, documents and help: diff read; `grep -rn 'do not count toward' loop src README.md site` → no result; `work` help in `loop/bin/loop:45` read. `README.md:553` "at most 3 times for one run" is about GitHub reruns, not this issue.
- 5, Basic English: changed text read; one unclear phrase (2-4). Text points need no mutant.
- Contract notes: the header of this audit has no `Contract notes:` line; the handoff says `None`. Nothing missing.
- Handoff "Disputed": the count of contract audits stays per issue (`contract_audit_count` reads notes and `sessions.jsonl`, code read). The contract says "with its own count" and does not say per run; per issue keeps the behavior of `main` and the README says "for the issue". I accept it; see `decision.md`.

## Not verified

- A count over a smaller new limit (3 audits, then `work --rounds 2` → `contract audits: 3 of 2`, audits refused): code reading says so; not run.
- `cargo +1.89 test --locked`: not run.
