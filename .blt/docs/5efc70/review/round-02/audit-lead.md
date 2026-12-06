# Audit: B98, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B98` printed `Code: matches the handoff (HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff 400475b90f4e untracked e69de29bb2d1)`. Audited the worktree `/config/workspace/Billet-b98` as it is (diff against `main`: `loop/bin/loop`, `loop/README.md`, `loop/SKILL.md`, `loop/roles/supervisor.md`, `tests/cli.rs`). `git status --short` of the worktree and of the main checkout is the same after the audit. Mutants and probes ran in a copy and in temporary repositories outside the project.

## Findings

### lead-1 (P3) A subagent file with no JSON line is counted; an unreadable one gives `n/a`

- Where: `loop/bin/loop:4163` (`report_tokens`: `grep -h -m 1 '^[[:space:]]*{' -- "$@" | jq ... length > 0`, one check for all files of the session); `loop/bin/loop:4158` (read check for each file).
- Problem: D3 of `round-01/decision.md` is a rule for each selected file: a file that "cannot be read, or none of its lines is JSON" gives `n/a` for the session. The read check is for each file, but the JSON check is for all files together: it passes when one file has a good first `{` line. So one bad subagent file gives `n/a` when it cannot be read, but is not seen when it has no JSON. Probe (temporary repository, `CLAUDE_CONFIG_DIR` of the probe): `dev1.jsonl` with one answer (10, 20, 30, 40) and `dev1/subagents/agent-x.jsonl` with the text `garbage`: row `10 20 30 40`. Same main file and `agent-x.jsonl` with mode 000: row `n/a n/a n/a n/a`.
- Reproduce: the probe above, `blt-loop report B1` of the branch.
- Expected: one rule for each selected file, for both checks: a file that cannot be read, or that is not JSON by the rule of 2-3, gives `n/a` in the four cells of its session; a test with a good main file and a `garbage` subagent file asserts `n/a` in the four cells.

## Verified claims

Gates (run in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (13 and 237 passed, 0 failed).

Previous decision (`round-01/decision.md`), each item:

- D1: the `cli` test binary run 16 times at the same time with `--exact loop_sessions_that_end_together_both_stay_recorded`: 16 exit 0.
- D2: `report_data` `sort_by([.start, .n])`; mutant `sort_by(.n)`: caught by `loop_report_lists_rows_in_the_order_of_the_first_start`.
- D3: mutant "JSON check off" (`if [ "$seen" != true ]` to `if false`): caught by `loop_report_shows_n_a_for_a_transcript_that_cannot_be_read`. Mutant "read check off" (`if [ ! -r "$file" ]` to `if false`): not caught by any `loop_report_` test (finding 2-1 of report 2, reproduced). README text: 2-3 (reproduced). Check across files: lead-1.
- D4: mutant `($wt | span)`: caught by `loop_report_counts_a_wait_that_overlaps_a_part_of_another_session`.
- D5: mutant without `map(select(good))`: caught by `loop_report_leaves_out_a_line_with_a_time_that_cannot_be_read`.
- D6: mutants `$q[0]` in place of `$q[$i - 1]`, and the exit condition dropped: both caught by `loop_report_starts_again_only_after_a_session_that_did_not_end_well`. README `### Report` (read in the diff) and `blt show B98` have the new text.

Mutant method: the first mutants ran in a copy whose `target/` was copied from the worktree; `env!("CARGO_MANIFEST_DIR")` in `tests/cli.rs:7562` pointed the tests to the worktree script, so all passed. After `rm -rf target` in the copy, a control mutant (`Run of` to `Ran of`) was caught by `loop_report_matches_the_design_of_a_run`, and the results above are from that build.

Contract notes: CA1 (owner designer, design text) is in the handoff as done with no code change; the report prints `0s` (probe output `waiting 0s`), as the contract audit says the developer may do. No finding.

Report 2, checked by probe:

- 2-1: reproduced (mutant above; probe with a mode 000 subagent file: branch `n/a`, the code without the read check would count the main file).
- 2-2: reproduced. Lines `dev 01`, `lead 01`, `dev 02` (ended) give `2 review rounds` and `round 02: no decision`; with a state directory for `dev 02` and a live pid: `1 review round, 2 sessions, ..., 1 session still running`, no `round 02` line. `$R` comes from `$roles`, which leaves out running sessions (`loop/bin/loop:4059`); design.md "Header": "R is the highest review round in `sessions.jsonl`".
- 2-3: reproduced. `dev1.jsonl` with line 1 `{"type":"user","truncated` and line 2 a good answer: row `n/a n/a n/a n/a`. `loop/README.md:344-346` says "has no JSON line".

Past the handoff, by probe:

- `report B999`: `blt: issue B999 not found`, exit 2; `report B1 x`, `report` and `report -h`: `blt-loop: usage: blt-loop report ID`, exit 2.
- Real data: `loop/bin/loop report B98` of the branch in the main checkout: exit 0 in 0.4 s, nine rows, `contract audit 1: changes needed`, `contract audit 2: accepted with notes, P3 1`, `round 01: changes needed, P1 1, P2 4, P3 1`, `round 02: no decision`, `questions to the person: 3`, `1 session still running` (this session). `git status --short` the same after it.
- Test environment: `loop_command` (`tests/cli.rs:7602-7617`) removes `CLAUDECODE`, `CLAUDE_CODE_SESSION_ID`, `CODEX_THREAD_ID`, `ANTIGRAVITY_AGENT`, `ANTIGRAVITY_CONVERSATION_ID`, `CLAUDE_CONFIG_DIR` and `CODEX_HOME`; `Report::command` sets fixture `CLAUDE_CONFIG_DIR` and `CODEX_HOME` (read).
- Codex session ID is taken from the log before `record_session` (`loop/bin/loop:3342-3351`), so the lines of a resumed codex session have one `session` value and count once (read).

Points without mutants: README and design text (read); points checked by probes above; points with mutants in round 01 that round 02 did not change (`audit-lead.md` and `audit-2.md` of round 01).

## Not verified

- Tokens and the supervisor window on a real `work` run with a supervisor line, and on a real Codex rollout: needs a run made with this branch.
