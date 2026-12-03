# Handoff: B72, round 01

## Summary

Moved the closer steps after the merge into `blt-loop close ID --finish [--summary TEXT]`, added automatic registry commits on `close` / closer session end (without archiving), added `Uncommitted:` and `--finish` `Next:` to `status` and `next_step`, updated the closer/supervisor roles and README, and added tests for every contract case.

## Changes

- `loop/bin/loop`: added `issue_files`, `issue_prefix`, `new_case`, `uncommitted_line`, `closer_session_running`, `pending_text`, `pending_refusal`, `commit_issue_files`, `close_recorded`, `close_usage`, `close_finish`, `finish_line`, `finish_failed`, `finish_run`, `finish_archived`, `close_checks`, `session_commit`; updated `usage` (internal form `close ID --finish [--summary TEXT]`), `render` (`{{FINISH}}`), `next_step` (`closed`), `registry_committed`, `role_close` (mapped step numbers 4 and 2), `role_status` (`Uncommitted:`), `session_launch` (`id=`), `session_run` (child `session _commit` after `record_session` when role is `closer` and no question is pending), `session_report` (prints `result` after `ended`), `session_answer` (removes `result`), `role_session` (`_commit`).
- `loop/roles/closer.md`: replaced removal, `blt close` and registry commit in the permission with `--finish`; removed registry commit subject rule.
- `loop/roles/closer-branch.md`: changed list count to 4; replaced steps 4 to 7 with step 4 (`{{FINISH}}`); updated last paragraph.
- `loop/roles/closer-main.md`: changed list count to 2; replaced steps 2 and 3 with step 2 (`{{FINISH}}`); updated last paragraph.
- `loop/roles/supervisor.md`: updated step 6 to report `Commit:` or `Not committed:` from `wait` before showing status.
- `loop/README.md`: updated row 5 of `## The loop`, `status`, `## Supervisor`, `session wait`, and closer `## Role details` for `--finish`, new step counts, commit subjects, and session end commits (`loop/SKILL.md` unchanged).
- `tests/cli.rs`: extracted `loop_shim_dir`, updated `Closer` helpers (`total`, `expected`, `run_step`, `shell`, `blt_loop`, `assert_closed`, `finish`) and `FAKE_AGENT` (`gate`, `gate_run`, `gate_question`), updated existing closer tests (`of 4`/`of 2`, `--finish`, `Close Closer issue`), `loop_shows_people_only_the_usage_forms`, `loop_contract_roles_take_blocked_issues_and_refuse_deferred_ones`, `loop_review_loop`, and added tests for all `Done when` items.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `--finish` own branch after merge (removes worktree, deletes branch, closes, commits `Close TITLE`, preserves staged/unstaged other issue files) | `tests/cli.rs:13992` (`loop_closer_finish_commits_only_issue_files_on_branch_and_main`) |
| `--finish` main checkout after step 1 (closes and commits `Close TITLE`) | `tests/cli.rs:13992` (`loop_closer_finish_commits_only_issue_files_on_branch_and_main`) |
| `--finish --summary` refuses when `close ID` refuses (open, `changes needed`, missing `Worktree:`), state and HEAD unchanged | `tests/cli.rs:14047` (`loop_closer_finish_refuses_invalid_states_and_before_merge`) |
| `--finish` before merge (with and without `--summary`) refuses first; after merge without `--summary` gives usage refusal | `tests/cli.rs:14047` (`loop_closer_finish_refuses_invalid_states_and_before_merge`) |
| Failed step (`refs/heads/b1.lock`): stdout only done step, stderr `failed; the steps before it are done.`, stays in review, resumes cleanly | `tests/cli.rs:14129` (`loop_closer_finish_stops_on_failed_step_and_resumes`) |
| Failed commit (`pre-commit` exit 1): refusal, HEAD and staged file kept; in session `session wait` prints `  Not committed: ...` | `tests/cli.rs:14163` (`loop_closer_finish_failed_commit_keeps_index_and_reports_in_session`) |
| Closed manually committed issue with worktree left: plain `close` gives `Start: step 4 of 4`; `--finish` removes worktree/branch with no `Commit:` line | `tests/cli.rs:14235` (`loop_closer_finish_with_closed_issue_and_worktree_left`) |
| `--finish` resumes closed merged issue with worktree left | `tests/cli.rs:14235` (`loop_closer_finish_with_closed_issue_and_worktree_left`) |
| Session `gate`: `--finish` defers commit, `status` shows `Uncommitted:` and pending `Next:`, second `--finish` and `close` refuse, `session wait` commits and clears `Uncommitted:` | `tests/cli.rs:14281` (`loop_closer_session_waits_and_commits_on_end`) |
| Session (`session one`) agent runs `--finish` itself (`gate_run`): one `Close TITLE` commit with `sessions.jsonl` end line; log shows pending commit line | `tests/cli.rs:14353` (`loop_closer_session_agent_runs_finish_and_commits_once`) |
| Session exit code 1 after `--finish`: `session wait` prints `  Commit:` after `ended, exit code 1` | `tests/cli.rs:14415` (`loop_closer_session_exit_one_b71_order_unmerged_left_steps_stopped_and_question`) |
| Session closer committed itself (B71 reversed): `  Commit: HASH Record the sessions of TITLE` with only `sessions.jsonl` | `tests/cli.rs:14415` |
| Session closer ran `blt close` without code on `main`: `  Not committed: ... not on main`, HEAD unchanged, `status` and refusals as specified | `tests/cli.rs:14415` |
| Session closer merged and closed by hand, worktree left: `  Not committed: ID has closer steps left: ...`, then `--finish` completes | `tests/cli.rs:14415` |
| Session closer stopped before merge: no result line, no commit | `tests/cli.rs:14415` |
| Session closer runs `--finish` then writes question (`gate_question`): no commit while waiting; `session answer` + resume commits question answer and both `sessions.jsonl` end lines | `tests/cli.rs:14415` |
| All session tests use one `XDG_STATE_HOME` (`d/xdg`) outside main and worktree | `tests/cli.rs` (`Closer::blt_loop`, `Closer::shell`, `Closer::session_cmd`) |
| B71 state without session; person's case (`close` refuses, `--finish` commits without archiving); nothing to commit; archive in progress; archived issue + `blt note` | `tests/cli.rs:14606` (`loop_closer_finish_b71_person_case_clean_and_archive_states`) |
| Root below repository top (`main/sub`, with and without `BLT_DIR`): `status` prints Root-relative paths and `--finish` commits only issue files | `tests/cli.rs:13935` (`loop_closer_commits_a_registry_in_a_subdirectory`), `tests/cli.rs:14606` |
| Closer role files have no manual remove/delete/close/commit step | `loop/roles/closer-branch.md`, `loop/roles/closer-main.md`, `loop/roles/closer.md` |
| Existing usage, decision 20, closer step-mapping, unchanged closer & archive tests | `tests/cli.rs:14731` (`loop_shows_people_only_the_usage_forms`), `tests/cli.rs:8926` (`loop_contract_roles_take_blocked_issues_and_refuse_deferred_ones`), `tests/cli.rs:7597` (`loop_review_loop`), `tests/cli.rs:13030-13991` |

## Checks run

- `sh -n loop/bin/loop`: exited 0.
- `cargo fmt && cargo fmt --check`: exited 0.
- `cargo clippy --all-targets -- -D warnings` and `cargo clippy -- -D warnings`: exited 0 (no warnings).
- `cargo test -q`: 11 unit tests passed, 0 failed; 195 integration tests (`tests/cli.rs`) passed, 0 failed.

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b72
Branch: b72-let-the-supervisor-commit-the-issue-files-that-the-closer-left
Fingerprint: HEAD cc679ea66ced91e10387309d91e7390b35306da7 diff 3283dc829355 untracked e69de29bb2d1
