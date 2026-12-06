# Audit: B98, round 01 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B98 --extra 2` printed: `Code: matches the handoff (HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff 8f61838c78a9 untracked e69de29bb2d1)`. The work is not committed; I read it as `git diff 6524163` (merge base with `main`) in `/config/workspace/Billet-b98`: `loop/bin/loop`, `loop/README.md`, `loop/SKILL.md`, `loop/roles/supervisor.md`, `tests/cli.rs`. `git status --short` in the worktree was the same at the end.

## Findings

### 2-1 (P2) Rows are in the order the sessions ended, not the order they started

- Where: `loop/bin/loop` `report_data` (`sort_by(.n)`, where `.n` is the line number in `sessions.jsonl`), and `report_table` (rows take the order of the `S` records).
- Problem: The description (Done when, "Rows") and the design say "in order of first start". A line is written to `sessions.jsonl` when a part ends, so `.n` is the end order. When two sessions run at the same time (lead and an extra auditor), the one that ended first comes first, also when it started later. The test for two sessions at the same time (`loop_report_splits_the_wall_time_in_three`, lead 100-160, `audit-2` 110-200) has start order equal to end order, so it cannot see this.
- Reproduce: probe repository with `blt init`, issue `B1`, and this `sessions.jsonl` (in this line order): `dev` 10:00:00-10:01:00, `audit-2` started 10:01:30 ended 10:02:00, `lead` started 10:01:10 ended 10:05:00; then `loop/bin/loop report B1`. Output rows: `dev`, `audit-2`, `lead`.
- Expected: rows `dev`, `lead`, `audit-2` (first `started` of each row), then `supervisor`, then `Total`. A test where a later-started session ends first.

### 2-2 (P2) A transcript that cannot be read gives `0`, not `n/a`

- Where: `loop/bin/loop` `report_tokens` (`cat "$@" 2>/dev/null | report_cells ...`) and `report_cells` (`cell(f)`: no answers gives `add // 0`).
- Problem: The description says "A value that cannot be read is `n/a`", and the design: "A transcript that is missing or cannot be read is not an error: its cells are `n/a`." The file exists, so it is selected; `cat` fails without a message, `jq` gets no lines, and the four cells are `0`. A file that is not JSON (`fromjson?` drops every line) also gives `0`. The person sees "no tokens used", which is wrong data. Only a missing file is tested (`loop_report_shows_n_a_and_sums_with_a_plus`).
- Reproduce: probe repository as in 2-1, `CLAUDE_CONFIG_DIR=$P/claude`, file `$P/claude/projects/x/s1.jsonl` with one `assistant` line (usage 5, 7, 11, 13) for session `s1` of `dev 01`. `report B1` gives `5 7 11 13`. After `chmod 000` on the file, the `dev` row is `0 0 0 0` and `Total` is `0 0 0 0`. A file with the text `garbage` for session `s2` gives `0 0 0 0` too.
- Expected: `n/a` in the four token cells of a session whose transcript cannot be read (and `+` or `n/a` in `Total` by the design's rule); exit code 0. A test for it.

### 2-3 (P2) No test for a wait that overlaps the active time of another session (mutant lives)

- Where: `loop/bin/loop` `report_data` (`($wt | cut($act)) as $W`); tests `loop_report_splits_the_wall_time_in_three` and the other `loop_report_*` tests.
- Problem: The description says waiting is "other time in which a session waited", so the three times add up to wall time, and Done when asks tests for "the three times for a session with a question, ... and two sessions at the same time". The mutant `($wt | cut($act))` -> `($wt | span)` (wait time not cut by active time) passes all 12 tests with `report` in the name. With it, active + waiting can be more than wall time; `other` is then cut to 0 and the header does not add up.
- Reproduce: in a copy of the worktree, change that one expression and run `cargo test --locked -q --test cli -- report`: `12 passed; 0 failed`. The product code is right: probe with `dev` parts 10:00:00-10:01:00 and 10:03:00-10:04:00 (one session) and `lead` 10:01:40-10:03:20 gives `wall time 4m00s, active 3m20s, waiting 40s, other 0s`; the mutant would give `waiting 2m00s`.
- Expected: a test with a question wait that overlaps another session's part, which asserts the header (for example the numbers above).

### 2-4 (P3) One bad line in `sessions.jsonl` makes the report say "no sessions yet"

- Where: `loop/bin/loop` `report_data` (`def e: (.[0:19] + "Z") | fromdateiso8601;` on every `started`, `part_started`, `ended`) and `role_report` (`data=$(report_data ...) || data=`, then `no sessions yet`).
- Problem: When one role line has an empty or bad time, `jq` stops with an error on standard error, and the report prints `Run of ID: no sessions yet` with exit code 0, also when other sessions ended. The design gives that text only for "no session ended". blt-loop itself always sets `ended` before `record_session`, so this needs a hand edit or a bad merge of the committed file; the text is then false.
- Reproduce: probe repository as in 2-1; add one line `{"role":"closer","round":"01",...,"ended":"","exit":""}` (or `"started":"bad"`), run `report B1`: `jq: error ... date "Z" does not match format` and `Run of B1: no sessions yet`, exit 0.
- Expected: the sessions with good lines are reported (the bad line is left out, or its time is `n/a`), or a refusal that names the line; never `no sessions yet` when sessions ended.

## Verified claims

Gates, run by me in `/config/workspace/Billet-b98`: `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (13 and 232 passed, 0 failed).

Points with mutants (copy of the worktree in a temporary directory, one change in `loop/bin/loop` each, only the named tests run):

| Mutant | Test | Result |
| --- | --- | --- |
| M1 supervisor window takes role lines of every run (`select((.run // "") == $r)` -> `select(true)`) | `loop_report_counts_the_supervisor_only_inside_its_run` | caught |
| M2 Claude answers not counted once per message ID (no `unique_by(.id)`) | `loop_report_matches_the_design_of_a_run` | caught |
| M3 running sessions not left out (empty key) | `loop_report_states_and_refusals` | caught |
| M4 `session_answer` does not write a new `part=` | `loop_records_the_parts_the_run_and_the_supervisor` | caught |
| M5 commit search does not leave out `.blt` (Close commit counted) | `loop_report_matches_the_design_of_a_run` | caught |
| M6 waiting not cut by active time | all `report` tests | not caught (2-3) |
| M7 old lines give numbers, not `n/a` | `loop_report_splits_the_wall_time_in_three` | caught |
| M8 questions counted by file | `loop_report_names_the_verdicts_questions_and_commits` | caught |
| M9 exit `0` counted as failed | `loop_report_names_the_verdicts_questions_and_commits` | caught |
| M10 `work` writes no supervisor line | `loop_records_the_parts_the_run_and_the_supervisor` | caught |
| M12 total without `+` | `loop_report_shows_n_a_and_sums_with_a_plus` | caught |
| M13 `1.0M` limit moved to 1000000 | `loop_report_writes_numbers_and_times_in_short_form` | caught |
| M14 `run=` empty in `info` | `loop_records_the_parts_the_run_and_the_supervisor` | caught |

Points without mutants, and why:

- Success mock-up byte for byte: the test is an `assert_eq!` on the full text (`tests/cli.rs:21413`), read; M2 and M5 show it is sensitive.
- Header singular forms, `, 1 session still running`, `-` for empty model and effort, round `00`: read in `report_table`; probes gave `1 review round`, `1 session`, `-  -` for empty codex model and effort, `1 session still running` with a live `pid` in the state directory (the running `dev` was left out of rows and times).
- Header times: probe of 2-3 (overlap and wait) gave the right numbers; probe of a real issue (`report B98` from the worktree code, main checkout) gave `wall time 9h18m, active 1h11m, waiting n/a, other n/a` for lines without `part_started`, and token counts; read only (`git status` the same).
- Claude token reading: on 40 real transcripts in `~/.claude/projects/-config-workspace-Billet`, no message ID has two different `usage` values, so taking the first line of an ID is safe.
- `CLAUDE_CODE_SESSION_ID` is set in this Claude Code session and names an existing transcript file, so a Claude supervisor gets tokens.
- Supervisor line does not change other readers: `contract_audit_count`, `recorded_failure` and `made_by` select by `role` (read, `loop/bin/loop:391-412`, `3435-3442`, `4415-4425`); test `loop_records_the_parts_the_run_and_the_supervisor` passes.
- Refusals: `report` with no ID, two args, `""`, `--x` (tests) and by probe `report` / `report B98 x`: `blt-loop: usage: blt-loop report ID`, exit 2; unknown issue `B9999`: `blt: issue B9999 not found`, exit 2.
- ASCII, no tab: `report B98 | grep -P '[^\x00-\x7f]|\t'` found nothing.
- Text points (no mutant needed): `usage()` line after `status` (diff); `supervisor.md` step 6 (diff, and the test `loop_work_tells_the_supervisor_to_show_the_report` checks the step text); `loop/README.md` `### Report` is inside `## Supervisor` (lines 279-340, before `## Roles from words`), with the mock-up, the four times, `Total` with parallel sessions, number and time forms, `n/a` and `+`, token sources, B100 and B101; the `sessions.jsonl` item names `part_started`, `run` and the `supervisor` line. Text is short and in Basic English.
- Test environment: `loop_command` removes `CLAUDECODE`, `CODEX_THREAD_ID`, `ANTIGRAVITY_AGENT`, `ANTIGRAVITY_CONVERSATION_ID`, `CLAUDE_CONFIG_DIR`, `CLAUDE_CODE_SESSION_ID`, `CODEX_HOME` (`tests/cli.rs:7604-7611`); `Report::command` sets `CLAUDE_CONFIG_DIR` and `CODEX_HOME` (`:21183-21190`).
- `loop/SKILL.md` change outside the contract (handoff "Disputed"): `report ID` added to `description` and `argument-hint`; needed by the existing test `loop_shows_people_only_the_usage_forms`, as the handoff says. Not a finding.

## Not verified

- A Codex session that goes on after an answer: if `codex exec resume` writes a new rollout file whose older-form `token_count` totals start again from 0, the older-form reader (last total over all files) would lose the first part. A real resumed Codex session would confirm it.
- The agy supervisor with `ANTIGRAVITY_CONVERSATION_ID`, and a real end-to-end `blt-loop work` where the supervisor shows the report (no agent run in this audit).
- A real B98 report counts `designer 00 started again`, `architect 00 started again` and `contract-audit 00 started again` for the normal second preparation pass after a contract audit with `changes needed`. This is the design's rule ("a second or later session of the same role in the same round", D12) and the code follows it; the lead may check that this is what the person wants.
