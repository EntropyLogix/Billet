# Handoff: B98, round 01

## Summary

New command `blt-loop report ID` (`role_report` and helpers in `loop/bin/loop`). `blt-loop` now records `part_started` and `run` in each `sessions.jsonl` line, and a `supervisor` line at each `work`. The code search of `accepted_on_main` also gives `FOUND_BASE` and `FOUND_TIP`, which the report uses. `supervisor.md` step 6, `usage()`, `loop/README.md` (`### Report`) and `loop/SKILL.md` (`report ID` in the syntax and in `argument-hint`) changed. The SKILL.md change is outside the contract text, but the existing test `loop_shows_people_only_the_usage_forms` needs it.

## Changes

- `loop/bin/loop`: `usage()` line; dispatch `report`; `record_session` (`part_started`, `run`); `session_launch` (`part=`, `run=` in `info`); `session_answer` (new `part=`); `record_supervisor` (called in `role_work`); `report_*` functions; `accepted_on_main` sets `FOUND_BASE` and `FOUND_TIP`.
- `loop/roles/supervisor.md`: step 6 runs `blt-loop report ID`.
- `loop/README.md`: `### Report`; the `sessions.jsonl` item.
- `loop/SKILL.md`: `report ID`.
- `tests/cli.rs`: `loop_command` also removes `CLAUDE_CODE_SESSION_ID` and `CODEX_HOME`; `Supervised::command` sets test `CLAUDE_CONFIG_DIR` and `CODEX_HOME`; three existing tests ignore `supervisor` lines; new `Report` fixture and tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| claude and codex rows with tokens; message ID once | `loop_report_matches_the_design_of_a_run` (tests/cli.rs:21399): transcripts repeat each message line; table equals the mock-up |
| agy row `n/a` in four cells; missing transcript as `n/a` row | `loop_report_shows_n_a_and_sums_with_a_plus` (:21430): agy supervisor row, `dev 01` row without transcript, `144+` totals |
| supervisor counts only answers in its run, also after a later `session one` run | `loop_report_counts_the_supervisor_only_inside_its_run` (:21458): answers before the run, at the last end second (counted), after it, and inside the later run (not counted) |
| subagent files, `archived_sessions`, older codex `token_count` files | `loop_report_reads_subagents_archives_and_older_codex_files` (:21504) |
| test env (config dirs, agent variables) | `loop_command` (:7609-7611) removes the variables; `Report::command` (:21172) and `Supervised::command` set `CLAUDE_CONFIG_DIR` and `CODEX_HOME` |
| `work` output step 6 with `blt-loop report ID` before `Next:` | `loop_work_tells_the_supervisor_to_show_the_report` (:21954) |
| `part_started` for each part, `run` in each line, supervisor line, no change in `status`, audit count, restarts | `loop_records_the_parts_the_run_and_the_supervisor` (:21967) (architect fails and starts again, then a question and an answer after 1.1 s; `status` equal before and after a second supervisor line) |
| report of a fixture run equals the design mock-up byte for byte | `loop_report_matches_the_design_of_a_run` (:21399): `assert_eq!` on the full text with the fixture's ID and commit hash; ASCII, no tab, no trailing space, no `Next:` |
| number and time forms; `-` for empty model and effort; total with `+` and `n/a` | `loop_report_writes_numbers_and_times_in_short_form` (:21712): `842`, `412.3k`, `999.9k`, `1.0M` at 999950, `12.4M`, `24s`, `3m02s`, `1h02m` |
| the three times: question, stopped run, failed and again, two at once, old lines, running | `loop_report_splits_the_wall_time_in_three` (:21579) |
| lines under the table: audits, rounds, questions, failures, commit | `loop_report_names_the_verdicts_questions_and_commits` (:21754), `loop_report_names_every_code_commit_of_the_change` (:21833); the single commit with a `Close` commit after it is in the mock-up test |
| states: empty, running only, still running in header, usage refusal, unknown issue, no file written, no lock | `loop_report_states_and_refusals` (:21891) (file listing with times equal before and after) |
| `usage()` line after `status`; `### Report` in README | `loop_report_states_and_refusals` checks the usage text; `### Report` is in `loop/README.md`; `loop_shows_people_only_the_usage_forms` passes |
| gates | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`: clean; `cargo test --locked`: 232 passed |

## Contract notes

- CA1 (P3, "No time is `0s`"): done, no code needed; a time of 0 seconds shows `0s` (`waiting 0s` in `loop_report_splits_the_wall_time_in_three`).

## Checks run

- `cargo fmt --check`: clean
- `cargo clippy --locked --all-targets -- -D warnings`: clean
- `cargo test --locked`: 13 and 232 tests passed, 0 failed

## Disputed

- Not verified: the report was run only on fixtures, not on a real run of `blt-loop work`. The real Claude and Codex transcript forms were read on this machine (a rollout has `token_usage_record` with no `model`, so the model of a codex answer comes from the last `turn_context`; architecture D6 says `payload.model`).
- A change that was committed before the handoff has an empty `Change:` line; the report then gives `commit: none` (architecture D11 says so).
- `loop/SKILL.md` was changed outside the contract text (see Summary).
- `round NN: unrecognized verdict` is printed for a verdict text that `verdict` does not know; the design does not say.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b98
Branch: b98-print-a-run-summary-with-tokens-after-blt-loop-work
Fingerprint: HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff 8f61838c78a9 untracked e69de29bb2d1
