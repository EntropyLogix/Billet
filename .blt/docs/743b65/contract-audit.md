# Contract audit: B72

## Verdict

no findings

## Findings

None. The contract (body of B72 at 2026-12-03 14:18:21 UTC) and `architecture.md` (decisions 1 to 21) agree with each other, with the person's answers in `questions/01-architect.md` and `questions/07-architect.md`, and with the code they name. Checks made, each against code I read:

- Order of the checks of `--finish` (usage, archived, checks of `role_close` of today, not merged, missing `--summary`) fits `role_close` in `loop/bin/loop`: the refusals of today (`closed_before_integration`, not accepted, no `Worktree:`/`Branch:` lines) come before any step, and only `store_change` (`handoff_code`, `main_code`) writes, which `Closer::state()` leaves out (`tests/cli.rs`, `Closer::state`).
- "Steps left are decided by the state" fits the old `start` values of `role_close` (own branch: 4 worktree listed, 5 branch left, 6/7 branch gone; main checkout: 3 when closed) and the `start = last && registry_committed` refusal.
- The session commit can find the registry: `locate` ends with `cd "$ROOT"`, so `session_launch` detaches `session _run` in ROOT, also when the worktree is removed later. `session_run` has no issue ID today (`info` has `root`, `docs`, `state`, no `id`), so the `id=` line of the contract is needed and named.
- The result line fits `session_report`: `session_run` writes the file `exit` last, so a result line written before it is there when `ended, ...` is printed; the question branch returns before the `ended` lines; `session_answer` removes `exit` and `reported` today, so removing the result line there is in the right place.
- `status_next` prints every `next_step` that is not exactly `none`, so `none: blt-loop commits the files of ID when this session ends` is printed by `status`.
- A closer session starts only for an issue in review (`role_checks`, `close`), so "closed by hand" never meets the session commit.
- `.blt/*/KEY.md` matches the registry also with `BLT_DIR`: `BLT_DIR` must name a `.blt` directory (`README.md`, `src/store.rs` `named_registry`), and `locate` sets ROOT to its parent.
- `git status --porcelain -- DOCS/summary.md` lists the file also when DOCS is not tracked (probe in a temporary repository), so the "archive in progress" rule has one meaning.
- Hooks: the archive commit runs `git commit` in a temporary git directory with `commondir`, so hooks run (`archive_candidate`); "a hook runs as with `git commit`, as for the archive commit" is consistent.
- Existing tests named by the contract exist and fit the stated changes: `loop_review_loop` (`Gone` asserts no `Next:`, line 7861), `loop_contract_roles_take_blocked_issues_and_refuse_deferred_ones` (`Closed`), `loop_closer_skips_close_for_a_closed_merged_issue` (`step 4 of 7`, then `7 of 7`), `loop_closer_resumes_after_each_step` (`total` 7 and 3), `loop_closer_commits_a_registry_in_a_subdirectory`, `loop_closer_rejects_closed_issue_with_unaccepted_decision` (checks only the text, so the new `Next:` does not change it), `refused_closed_unchanged` (its `Next:` is fixed text in `closed_before_integration`, not `next_step`). Helpers `Closer::expected`, `shell`, `run_step`, `assert_closed`, `blt_loop`, `finish`, `state` exist; `Closer::shell` sets `XDG_STATE_HOME` to `d/xdg`; the fake agent has `FAKE_ACT` `gate` and `FAKE_RESUME`.

## Sources

- `cd /config/workspace/Billet && blt show B72` (contract, history, notes).
- `.blt/docs/743b65/architecture.md`, `questions/01-architect.md`, `questions/07-architect.md`, `sessions.jsonl`.
- `AGENTS.md`, `README.md` (`BLT_DIR`), `src/store.rs` (`named_registry`).
- `loop/bin/loop`: `usage`, `refuse`, `locate`, `load`, `render`, `status_next`, `next_step`, `closer_lines` to `role_close`, `loop_command_str`, `archive_state`, `archive_next`, `archive_candidate`, `archive_commit_apply`, `role_status`, `state_dir`, `launch`, `session_dirs`, `session_running`, `question_pending`, `record_session`, `session_run`, `role_checks`, `need_run`, `session_start`, `session_one`, `session_launch`, `session_report`, `session_wait`, `session_answer`, `session_stop`.
- `loop/roles/closer.md`, `closer-branch.md`, `closer-main.md`, `supervisor.md`; `loop/README.md` (loop table, section list).
- `tests/cli.rs`: `loop_command`, `FAKE_AGENT`, `Supervised`, `Closer` and its helpers, the closer tests named above, `loop_review_loop` (case `Gone`).
- Probe: `git status --porcelain -- d/k/summary.md` in a new repository with `d/k` not tracked prints `?? d/k/summary.md`.

## Not verified

- The probe of decision 20 (only two existing tests change by the new `Next:`): I did not run the test suite with a changed `next_step`.
- Whether `git branch -d` fails with a `refs/heads/BRANCH.lock` file on every git version used by the gates; I did not run it.
- Basic English of the future role files and README text: it does not exist yet; the developer's auditors check it.
