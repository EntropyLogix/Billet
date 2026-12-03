# Audit: B72, round 01 (lead)

## Verdict

changes needed

## Code state

Worktree `/config/workspace/Billet-b72` (branch `b72-let-the-supervisor-commit-the-issue-files-that-the-closer-left`): matches the handoff (`HEAD cc679ea66ced91e10387309d91e7390b35306da7 diff 3283dc829355 untracked e69de29bb2d1`).

## Findings

### lead-1 (P1) Flaky test fails when random issue keys sort in reverse order

- Where: `tests/cli.rs:14025-14028` (`loop_closer_finish_commits_only_issue_files_on_branch_and_main`)
- Problem: The test compares the two-line `git status --porcelain --untracked-files=all` output with a fixed line order (`A  <c.other_file>\n M <other_unstaged_file>\n`). Both files have random 6-hex-character Billet keys, and `git status --porcelain` sorts paths alphabetically. Whenever `other_unstaged_file` sorts before `c.other_file` (about half of runs), the test fails and breaks the `cargo test` gate. In the same branch sub-test, removal of the worktree directory and deletion of branch `b1` are checked only from stdout text, not from git/disk state.
- Reproduce: Run `cd /config/workspace/Billet-b72 && cargo test -q`. Failed on the first full run: `left: " M .blt/open/2f35ee.md\nA  .blt/open/32db0e.md\n"`, `right: "A  .blt/open/32db0e.md\n M .blt/open/2f35ee.md\n"`.
- Expected: Compare the `git status` lines independent of random key order (for example, sort the expected lines), so the test passes on every run. Also assert that the worktree directory no longer exists and branch `b1` is gone.

### lead-2 (P2) Missing unchanged-state assertions for the open issue refusal case

- Where: `tests/cli.rs:14049-14056` (`loop_closer_finish_refuses_invalid_states_and_before_merge`)
- Problem: The contract `Done when` says that each of the three invalid `--finish --summary TEXT` cases (`changes needed`, `open`, missing `Worktree:`) checks that `Closer::state()` and `HEAD` do not change and the issue is not closed. The test checks `c.state()` and `HEAD` for `changes needed` and `c.state()` (which includes `HEAD` and `c.id` status) for missing `Worktree:`, but checks only refusal text equality for `open` (it does not check `c.state()`, `HEAD`, or that `open` stays `open`).
- Reproduce: Read `tests/cli.rs:14049-14056` and `blt show B72` (`Done when`, third bullet).
- Expected: Assert around the `open` `--finish --summary` call that `c.state()` and `HEAD` do not change and that the status of `open` stays `"open"`.

### lead-3 (P3) Outdated closer step description in loop/README.md

- Where: `loop/README.md:543-545`
- Problem: Under `## Role details` for the closer, the text still says: "With that proof, `blt close` counts as done and is not printed, and blt-loop prints the other steps that are not done." `blt close` is no longer a printed step of the closer role; it moved into `blt-loop close ID --finish`, and on a closed issue blt-loop prints the finish step without `--summary TEXT`.
- Reproduce: Read `loop/README.md:541-546` and compare with `loop/roles/closer-branch.md` and `loop/roles/closer-main.md`.
- Expected: Update that sentence in Basic English so it matches the new closer steps (blt-loop prints the finish step without `--summary TEXT`, and `--finish` skips `blt close`).

## Verified claims

- Gates run in `/config/workspace/Billet-b72`: `sh -n loop/bin/loop`, `cargo fmt --check`, and `cargo clippy --all-targets -- -D warnings` passed (exit 0); `cargo test -q` passed 11 unit tests and 194 of 195 integration tests, with 1 failure (`lead-1`).
- Verified by reading code, tests, role files, `loop/README.md`, and `git diff HEAD -- loop/SKILL.md` (empty): `loop/SKILL.md` is unchanged; `loop/roles/closer.md`, `closer-branch.md`, `closer-main.md`, `supervisor.md`, and the updated sections of `loop/README.md` are in Basic English and match the contract (except `lead-3`); `usage` lists `close ID --finish [--summary TEXT]` after `archive --finish ID...`; all session tests use `XDG_STATE_HOME` set to `d/xdg` outside main and the worktree; existing tests match the contract rules.
- Probes (in a temporary directory under `tmp/`, deleted at the end):
  - Staged rename of `.blt/open/KEY.md` to `.blt/closed/KEY.md` alongside other staged (`A`), partially staged (`MM`), and staged-deleted (`D`) files: `status` lists both `.blt/closed/KEY.md` and `.blt/open/KEY.md`; `--finish` commits only the issue file with subject `Close TITLE` and keeps `A`, `MM`, and `D` on the other files.
  - `--finish --summary "ignored text"` on a closed issue: exits 0, ignores `--summary`, prints no extra output, commits with `Close TITLE`.
  - Locked `.git/index.lock` during `--finish`: exits 2, prints nothing to stdout, prints git error + refusal + `Next: fix the cause, then run blt-loop close B1 --finish` to stderr, keeps `HEAD` and other staged files unchanged.
  - Deleted `DOCS/summary.md` with another doc file present: `status` shows no `Uncommitted:` and `Next: optional: blt-loop archive B1`; `--finish` refuses as archived or being archived (exit 2).
- Mutants (in a temporary copy of `/config/workspace/Billet-b72` under `tmp/`, deleted at the end; baseline test passed before mutating):
  - Commit index isolation (`commit_issue_files` commits real index instead of temp index) — caught by `loop_closer_finish_failed_commit_keeps_index_and_reports_in_session`.
  - Commit subject selection (`commit_issue_files` always uses `Close TITLE`) — caught by `loop_closer_session_exit_one_b71_order_unmerged_left_steps_stopped_and_question`.
  - Code checks on not-closed issues (`finish_run` skips `close_checks` when `STATUS != closed`) — caught by `loop_closer_finish_refuses_invalid_states_and_before_merge`.
  - Refusal order (`finish_run` checks missing `--summary` before not-merged) — caught by `loop_closer_finish_refuses_invalid_states_and_before_merge`.
  - Archive-in-progress guard (`finish_run` drops `DOCS/summary.md` status check) — caught by `loop_closer_finish_b71_person_case_clean_and_archive_states`.
  - Own-session exclusion (`closer_session_running` drops `OWN_SESSION` skip) — caught by `loop_closer_session_waits_and_commits_on_end`.
  - Deferred commit in closer session (`finish_run` commits even while closer session runs) — caught by `loop_closer_session_agent_runs_finish_and_commits_once`.
  - Pending question guard (`session_run` commits even when `question_pending`) — caught by `loop_closer_session_exit_one_b71_order_unmerged_left_steps_stopped_and_question`.
  - Session commit with steps left (`finish_run` skips `Not committed: ... has closer steps left` check) — caught by `loop_closer_session_exit_one_b71_order_unmerged_left_steps_stopped_and_question`.
  - Decision 18 closed-committed issue with worktree left (`finish_run` refuses whenever `STATUS = closed`) — caught by `loop_closer_finish_with_closed_issue_and_worktree_left`.
  - Failed step stdout (`finish_failed` prints `ID: finished` on stdout) — caught by `loop_closer_finish_stops_on_failed_step_and_resumes`.
  - Subdirectory path prefix stripping (`uncommitted_line` prints repo-top paths without stripping `issue_pre`) — caught by `loop_closer_finish_b71_person_case_clean_and_archive_states`.
- Points without mutants: role file text, `README.md`, `usage` text, and `SKILL.md` (text/document points); `--summary TEXT` ignored on a closed issue (checked by probe; also confirmed no test asserts it directly, and `Done when` requires no test for it); `index.lock` failure and deleted `summary.md` (checked by probes).

## Not verified

- Root outside a git repository on a closed issue: `blt init` inside `tmp/` under the Billet repository refused to nest `.blt`; read `issue_files` and `new_case` (`loop/bin/loop:1338-1358`) and confirmed `git status` exits non-zero with empty output so `new_case` returns 1. Running a probe outside any `.blt` parent would confirm it directly.
