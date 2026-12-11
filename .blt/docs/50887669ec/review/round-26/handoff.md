# Handoff: B129, round 26

## Summary

Stage 7 ports the closer and its six internal forms to Rust. Stage 6
was accepted and committed at `3ed030c` before this stage began. No
work on stage 8 began.

## Changes

- Rust checks the handoff, shows the remaining steps, checks the gates,
  runs rebase and conflict approval, and finishes the close.
- The shell hands off `close ID`, `--finish`, `--rebase`,
  `--approve-conflict`, `--finish-conflict`, `--check-base`, and
  `--gates-passed`. Archive close, `archive`, and session steps stay in
  the shell.
- The Linux recorder saved 14 cases from `git archive v1.5.0 loop`:
  13 for the port and one for the shell archive route. No written
  case was added. A call can pass a key from the previous call to the
  next one. The tests compare force-free Git steps, saved gate state,
  the report, and the issue files. Blob and tree ids stay as printed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: usage and refusals | `tests/golden/loop/close/{forms,refusals,mismatch,registry,closed}/expected.json`: exact output, exit code and changed files for the usage forms, bad keys and checks, wrong state, bad handoff, and registry refusals. |
| D1: branch and main closers | `tests/golden/loop/close/{branch,branch-empty,main,main-empty}/expected.json`: step 1, later steps, accepted code, the close commit, and the refusal after the commit. `loop_closer_finish_commits_only_issue_files_on_branch_and_main` checks that unrelated staged and unstaged files are not taken. |
| D1: gates | `tests/golden/loop/close/{branch-gates,main-gates}/expected.json`: still valid, run again, wrong check, save the printed pass, saved files and finish. `loop_closer_main_rechecks_bytes_hidden_by_git_clean_rules` checks that a file byte change hidden by Git's clean filter makes the gate invalid. |
| D1: conflict and gitlinks | `tests/golden/loop/close/{conflict,gitlink}/expected.json`: rebase aborts and prints the key; a different key refuses; approval leaves a stop; fixing the file, saving the gates and merging let `--finish-conflict` write and commit the report. The gitlink case checks the stop file. |
| D1: `--finish` failure and retry | `tests/cli.rs`, `loop_closer_finish_stops_on_failed_step_and_resumes` and `loop_closer_finish_failed_commit_keeps_index_and_reports_in_session`: failed branch deletion stops after removing the worktree; a failed commit leaves the real index as it was; the retry finishes without repeating a completed step or adding another code note. |
| D1: `--rebase` failure and retry | `tests/cli.rs`, `loop_closer_rebase_stops_on_git_failure_and_retries`: Git refuses in its pre-rebase hook. The hand-off and shell give the same bytes and exit code. Both heads and the worktree stay clean and no approval is saved. After the hook is removed, rebase puts the accepted bytes on the new base. |
| D1: `--finish-conflict` failure and retry | `tests/cli.rs`, `loop_closer_conflict_with_approval_finishes_and_records_fix`: a locked worktree stops finish after the report. A different report blocks finish without changing the report, worktree or issue state. The retry with the first report finishes and commits it. |
| D1: code proof | `tests/cli.rs`, `loop_closer_refuses_when_main_absorbs_part_of_the_change`: if the new base already has part of the accepted change, the reverse tree check refuses where the forward check alone would pass. The shell gives the same refusal. |
| D1: shell scope | `tests/golden/loop/close/archive-routing/expected.json` and `loop_close_archive_validates_summaries_and_warns_on_changes_needed`: archive close still runs the shell summary checks. `git diff` shows only the `close)` hand-off changed in `loop/bin/loop`. |
| D1 and QA: mutants | In a scratch copy, tests failed when a mutant skipped the final-step refusal, accepted a wrong branch gate check or wrong main gate byte state, skipped the reverse tree proof, ignored a failed rebase, allowed a conflict without saved gates, missed a gitlink stop, took a different conflict report, continued after failed branch deletion, added a second code note, risked an ignored file, or sent archive close to Rust. The gate and finish commands from CLI test output also use the hand-off. |
| D1 and Done when 2/4/10: record and replay | The recorder accepted all stage 7 cases from `v1.5.0`. After the port, `cargo test --locked -q` passed both Unix replays and all CLI tests. The case at `close/branch/expected.json` checks a named commit and raw `Change` and `Change tree` ids. The tests check Git refs and files; the new cases omit Git index stat bytes and the object cache from file snapshots. |
| Q3 and QB | The diff starts at the accepted stage 6 commit `3ed030c` and is limited to stage 7. No commit, push, CI run or install from the branch. |
| Later stages | Not checked here: final install and package, direct entry on all systems, removal of the shell, session start checks, and the full prompt audit. Windows Clippy checks this stage; no Windows or macOS test run was made. |

## Contract notes

The start header showed no `Contract notes:`. The note of 2026-12-11
05:08:03 says not to run CI in this role. No CI run was started.

## Checks run

- `BLT_LOOP_GOLDEN=record BLT_LOOP_GOLDEN_RECORD_PREFIX=close/ cargo test --locked -q --test loop_golden loop_goldens -- --exact`: passed.
- `cargo test --locked -q --test cli loop_closer`: 94 passed.
- `cargo fmt --check` and `cargo clippy --locked -q --all-targets -- -D warnings`: passed.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: each passed all 442 CLI tests and the other tests. One earlier stable run lost the session process before `kill` in `loop_session_does_not_start_a_gone_role_again`; the test passed alone and the last full run passed.
- `cargo clippy --locked -q --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`: passed.
- `git diff --check`: passed. `git status --short` showed only stage 7 changes.

## Disputed

None.

## Unrelated problems recorded

Scratch cleanup also removed old ignored files: `tmp/ci-win.log`,
`tmp/expected_hashes_before.txt`, `tmp/expected_hashes_after.txt`, and
the old `tmp/fp-probe` and `tmp/nogit-probe*` folders. No tracked file
was lost. `tmp/nav-loop-v150.sh` was made again from the `v1.5.0` tag;
no local copy of the other old files was found.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 3ed030cb21f02c0a3786304b3933c7a80c530538 diff b637f11b6e37 untracked ce7b21e26acf
