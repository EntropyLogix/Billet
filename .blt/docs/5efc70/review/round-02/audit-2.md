# Audit: B98, round 02 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B98 --extra 2` printed `Code: matches the handoff (HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff 400475b90f4e untracked e69de29bb2d1)`. Audited the worktree `/config/workspace/Billet-b98` as it is: diff against `main` (`6524163`, the merge base) in `loop/bin/loop`, `loop/README.md`, `loop/SKILL.md`, `loop/roles/supervisor.md`, `tests/cli.rs`; no new files. After the audit `git status --short` of the worktree and of the main checkout is the same as before.

## Findings

### 2-1 (P3) No test catches a lost read check for one of several transcript files

- Where: `loop/bin/loop` `report_tokens` (the loop `if [ ! -r "$file" ]`); `tests/cli.rs` `loop_report_shows_n_a_for_a_transcript_that_cannot_be_read`.
- Problem: Mutant: `if [ ! -r "$file" ]; then` changed to `if false; then`. All `loop_report_` tests pass (`cargo test --test cli loop_report_` in a copy). The test has only one file per session; with one unreadable file the `grep` of the "JSON line" check gives nothing, so the cells are `n/a` with or without the read check. The case the check is for (D3 of `round-01/decision.md`: "a selected transcript file cannot be read"; handoff "Disputed": one unreadable subagent file gives `n/a` for the session) has no test. Probe (temporary repository, `CLAUDE_CONFIG_DIR` of the probe): main file `dev1.jsonl` with one answer (10, 20, 30, 40) and `dev1/subagents/agent-x.jsonl` with mode 000: the branch gives `n/a` in the four cells; the mutant gives `10 20 30 40`.
- Reproduce: in a copy of the worktree, make the mutant above and run `cargo test --locked --test cli loop_report_`: passes. Then the probe above with each script.
- Expected: a test where a session has a readable main file and an unreadable subagent file, which asserts `n/a` in the four cells; the mutant then fails it.

### 2-2 (P3) A round whose only lines are of a running session is not counted

- Where: `loop/bin/loop` `report_data` (`$R` from `$roles`, which leaves out the lines of running sessions) and `role_report` (`report_verdicts "${rounds:-0}"`).
- Problem: design.md "Header": "R is the highest review round in `sessions.jsonl`". D7 leaves a running session out of "the table, the sums and the header times", not out of R. A session that asked a question and runs again after the answer has lines in `sessions.jsonl`, but its round is not counted. Probe: lines `dev 01`, `lead 01` (ended) and `dev 02` (first part ended, exit 0); a state directory with `dev`/`02`/same `started` and the pid of a live process. Output: `Run of B1: 1 review round, 2 sessions, ..., 1 session still running`, and under the table `round 01: no decision`, no `round 02` line.
- Reproduce: the probe above (`report B1` with `XDG_STATE_HOME` of the probe).
- Expected: `2 review rounds` and a `round 02: no decision` line, as `sessions.jsonl` has round `02`; or, if leaving it out is the intent, design and README say so.

### 2-3 (P3) README says "no JSON line", the code reads only the first `{` line

- Where: `loop/README.md` `### Report`, last item ("A transcript that cannot be read, or has no JSON line, gives `n/a`"); `loop/bin/loop` `report_tokens` (`grep -h -m 1 '^[[:space:]]*{'`).
- Problem: A file with JSON lines whose first `{` line is not JSON gives `n/a`. Probe: `dev1.jsonl` with line 1 `{"type":"user","truncated` and line 2 a good answer (10, 20, 30, 40): row `n/a n/a n/a n/a`. The README (read by agents) and D3 of the decision ("none of its lines is JSON") say this file has JSON lines and so gives its counts. The handoff names the choice under "Disputed"; the README text was not made to match it.
- Reproduce: the probe above.
- Expected: README text and behavior give one rule: either the README says the first line that starts with `{` decides, or a file with any JSON line is counted.

## Verified claims

Gates (run in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (13 and 237 passed, 0 failed).

Previous decision (`round-01/decision.md`):

- D1: test binary of a copy run 16 times at the same time with `--exact loop_sessions_that_end_together_both_stay_recorded`: 16 exit 0. Read `tests/cli.rs:12539-12551`: the loop waits for 2 lines that are not `supervisor`.
- D2: `report_data` `sort_by([.start, .n])`; `loop_report_lists_rows_in_the_order_of_the_first_start` asserts `dev, lead, audit-2, supervisor, Total` with the decision's times. Mutant `sort_by(.n)`: caught.
- D3: test asserts `n/a` x4 for mode 000 and `garbage`, `0` x4 for JSON without answers, `+` in `Total`, exit 0 (`r.text()`). Mutant "JSON line" check off: caught. Mutant read check off: not caught (2-1). README text: 2-3.
- D4: `loop_report_counts_a_wait_that_overlaps_a_part_of_another_session` asserts `wall time 4m00s, active 3m20s, waiting 40s, other 0s`. Mutant `($wt | span)`: caught.
- D5: `def good` in `report_data`; test asserts exit 0, empty standard error, only the `dev` row, and `no sessions yet` for one bad line. Mutant without `(.ended | ok)`: caught.
- D6: `report_data` compares each session with the session before it (by start) of the role and round; README `### Report` and `blt show B98` have the new text. Mutants: `stopped`/`gone` dropped: caught; `$q[0]` in place of `$q[$i - 1]`: caught.

Other points with mutants (all in a copy, only `loop_report_` or `loop_records_the_parts` tests run):

- Supervisor window: filter on `$win` off: caught.
- Claude message ID once: `unique_by(.id)` off: caught.
- Failed only for exit other than 0: `!= "0"` off: caught.
- Running sessions left out: exclusion off: caught.
- Questions count each `## Question`: count files: caught.
- Commit line only with files outside `.blt/`: filter off: caught.
- `part` set on resume (`session_answer`): line off: `loop_records_the_parts_the_run_and_the_supervisor` fails.
- `record_supervisor` off: `loop_records_the_parts_the_run_and_the_supervisor` fails (`loop_report_` tests use fixtures and pass, as expected).

Points without mutants:

- Usage line, `### Report` in `## Supervisor` (README lines 279-347), supervisor.md step 6, SKILL.md syntax: text; read in the diff. Usage line same bytes as design.md line 249 (`grep | cat -A`).
- Real data: `loop/bin/loop report B98` of the branch, run in the main checkout: exit 0, ASCII table, old lines give `waiting n/a, other n/a`, `contract audit 2: accepted with notes, P3 1`, `round 01: changes needed, P1 1, P2 4, P3 1` (matches the `## Changes` of `decision.md`), `sessions failed or started again: 2 (dev 01 failed, dev 01 started again)` (first `dev 01` line has exit `1`), `1 session still running` (this session). `git status` the same after it.
- `report_code_commits` changes `STATE` through `accepted_on_main`, but runs in a subshell `( )`; `report_commit` after it still reads the right state (read).
- Report writes no file: `state_dir` only sets variables; `session_running` only reads (read).

## Not verified

- Tokens and supervisor window on a real Codex rollout and on a real `work` run with a supervisor line: needs a run made with this branch.
- Two Codex files of one session (`sessions/` and `archived_sessions/`) with `token_count` totals: the totals of both files go into one list; would need a real resumed or archived Codex session.
