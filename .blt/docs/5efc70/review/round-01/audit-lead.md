# Audit: B98, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B98` printed: `Code: matches the handoff (HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff 8f61838c78a9 untracked e69de29bb2d1)`. The work is not committed; I read it as `git diff 6524163` in `/config/workspace/Billet-b98` (`loop/bin/loop`, `loop/README.md`, `loop/SKILL.md`, `loop/roles/supervisor.md`, `tests/cli.rs`). `git status --short` there was the same at the end.

## Findings

### lead-1 (P1) A changed test fails at random: the full test suite does not pass

- Where: `tests/cli.rs:12542` (`loop_sessions_that_end_together_both_stay_recorded`, wait loop `t.lines().count() >= 2`), assert at `tests/cli.rs:12553`.
- Problem: `work` now writes a `supervisor` line first (`CLAUDE_SESSION` sets `CLAUDECODE=1`). The wait loop still stops at 2 lines, so it stops when only one of the two role lines is in the file. The dev changed the assert to leave out `supervisor` lines, but not the wait condition. Before B98 the file had no supervisor line, so 2 lines meant both roles.
- Reproduce: `cargo test --locked -q` in the worktree (my run): `loop_sessions_that_end_together_both_stay_recorded --- FAILED`, panic at `tests/cli.rs:12553:5`, `231 passed; 1 failed`. Alone it passes 6 of 6 times. The test binary run 16 times at the same time: 8 exit 0, 8 exit 101; the failure text shows the file with only the `supervisor` line and the `dev` line.
- Expected: the wait goes on until both role lines (not counting `supervisor` lines) are in the file; 16 parallel runs of the test all pass; the full suite passes.

## Verified claims

Gates, my run in `/config/workspace/Billet-b98`: `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q`: 13 passed, then `231 passed; 1 failed` (lead-1). The handoff claim "232 passed" is true only when the race does not happen.

Findings of report 2, checked by me:

- 2-1: probe repository (`blt init`, `B1`), `sessions.jsonl` with `dev` 10:00:00-10:01:00, then `audit-2` 10:01:30-10:02:00, then `lead` 10:01:10-10:05:00: rows `dev`, `audit-2`, `lead`. Confirmed: rows are in the order of the lines, not of the first start.
- 2-2: same probe, `CLAUDE_CONFIG_DIR` with `s1.jsonl` (one answer 5, 7, 11, 13): row `5 7 11 13`; after `chmod 000` the row is `0 0 0 0`. `s2.jsonl` with the text `garbage`: `audit-2` row `0 0 0 0`, and the total has no `+` from it. Confirmed.
- 2-3: read `loop_report_splits_the_wall_time_in_three` (`tests/cli.rs:21579`): in every case the wait of `dev 01` (the standard fixture) has no other part in it, and the cases with sessions at the same time have no wait. So no test sees `cut($act)`. Confirmed by reading; mutant result taken from report 2.
- 2-4: same probe plus one line with `"started":"bad"`: `jq: error ... date "badZ" does not match format` and `Run of B1: no sessions yet`, exit 0. Confirmed.

Points without own mutants, and why:

- Mutants of report 2 (M1-M14) cover the supervisor window, message ID once, running sessions, parts, the `.blt` exclusion, old lines, question count, failed exit, the supervisor line, `+` totals, the `1.0M` limit and `run=`. I did not repeat them.
- Real report: `loop/bin/loop report B98` (worktree script, main checkout): header `1 review round, 9 sessions, wall time 9h24m, active 1h17m, waiting n/a, other n/a, 1 session still running` (this lead session is left out), token cells for all role rows, `contract audit 1: changes needed`, `contract audit 2: accepted with notes, P3 1`, `round 01: no decision`, `questions to the person: 1`, `commit: none`, exit 0; `git status --short` the same before and after.
- Commit search (D11): read `report_code_commits` and `accepted_on_main` (`loop/bin/loop:1385-1408`): with a `Close` commit on top, `j=2` matches and the `Close` commit is then left out by the `.blt` filter; it runs in a subshell, so `close` state is not changed.
- `supervisor.md` step 6 and its test (`tests/cli.rs:21954`), `usage()` line, README `### Report` (diff read): as the contract says, Basic English.
- Supervisor line and other readers: `contract_audit_count` (`loop/bin/loop:391`) and `made_by` select by role; `loop_records_the_parts_the_run_and_the_supervisor` checks `status` equal before and after a second supervisor line and the refusal of a new architect session. Its contract audit count check is weak (no contract audit line in the fixture), but a supervisor line has `exit` `""`, which that count never takes.
- Contract notes: CA1 is in the handoff as done (`0s` for zero time); the running mock-up and `waiting 0s` in the tests agree.

## Not verified

- A resumed Codex session with older `token_count` files (report 2 "Not verified"): needs a real resumed Codex session.
- A real `blt-loop work` where the supervisor shows the report (no agent run in this audit).
