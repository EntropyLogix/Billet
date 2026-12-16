# Audit: B179, round 01 (lead)

## Verdict

changes needed (one P3), pending the person's choice; all contract points work.

## Code state

Code matches the handoff (HEAD ff328a9, diff a7231cd5c09c, untracked 9e50a8bfccc8). No other auditor reports; this is the only one.

## Findings

### lead-1 (P3) A failed commit leaves the notes staged and gives no reason

- Kind: forced failure
- Where: `src/loop/navigate/commit.rs` (`run`: `git add -A` before `git commit`; both failures give the fixed text `git commit failed` / `git add failed`)
- Problem: when `git commit` fails (pre-commit hook exits 1), the notes files stay staged in the index (`M  .navigator/index.md`, `A  .navigator/topics/hk.md`). The output is only `Not committed: git commit failed`, with no reason from Git.
- Reproduce: project repo, `navigator_commit` on, `.git/hooks/pre-commit` = `exit 1`, `blt-loop navigate topic hk`; then `git status --short`. Same with `.git/index.lock` present: `Not committed: git add failed`.
- Expected: after a failed commit the index is as before the command (or the person is told the notes are staged), and the message gives Git's reason. A later `navigate commit` does commit (checked).

## Verified claims

Gates, run by me in the worktree: `cargo fmt --all -- --check` ok; `cargo clippy --locked --all-targets -- -D warnings` ok; `cargo test --locked`: 14 + 47 + 582 (1 ignored) + 23 passed, 0 failed.

Contract points (probe = script in a temporary dir with the built `blt-loop`; test = handoff test, run and read):
- 1 `navigate commit` commits only notes (`--only`), message names edits: test `loop_navigator_commit_records_notes_edits`; probe: after `topic`, `decide` the log has `Add topic api`, `Record decision 1 in api`. Other staged file (`s`) stayed `A`, changed file (`a`) stayed ` M` (probe + `loop_navigator_commit_keeps_other_changes`). No changes: `No changes to commit`, exit 0.
- 2 Setting `navigator_commit` on/off, default off, warning for notes in the project repo: probe `blt-loop config` prints `Commit notes: off|on` and the warning; test `loop_navigator_config_shows_commit_setting_and_warns_for_project_notes`.
- 3 Setting on: each edit commits, no `Not committed`: probe with make, topic, decide, pause, resume, chapter, use: one commit each (`Pause notes`, `Resume notes`, `Add chapter auth`, `Use chapter auth`); test `loop_navigator_commit_setting_commits_each_edit`.
- 4 Skip during merge, rebase, cherry-pick: probe with `MERGE_HEAD` and `CHERRY_PICK_HEAD` files: `Not committed: merge in progress`, `cherry-pick in progress`, no commit; the next `navigate commit` committed both edits in one commit. Rebase: test `loop_navigator_commit_skips_during_rebase`.
- 5 Start shows setting, role text: probe `navigate` prints `Commit notes: on`; diff of `loop/roles/navigator.md` and `config.md` read; Basic English, short.
- Contract notes: the handoff says none; the issue has none.

Mutants (in a copy in a temporary dir, tests `loop_navigator_commit*` and `loop_navigator_config*`, all caught):
- M1 commit without the path list: 4 tests failed.
- M2 operation skip removed: 1 failed.
- M3 no-change check removed: 1 failed.
- M4 setting ignored (never auto commit): 2 failed.
- M5 message always a count: 3 failed.
- Text and documents (role text, README): no mutants.
- Note: my first mutant runs passed by mistake, because the copied test binary pointed to the original target. I ran `cargo clean -p blt` and ran them again.

First round cases:
- files missing, unreadable, not made by the tool, empty: checked by a probe: notes ignored by `.gitignore` give `No changes to commit`. `place` into a dir with `.git` is refused by the existing check. Notes files not made by the tool are refused by the existing layout check (test near `tests/cli.rs:42200`).
- tool failing in the middle: checked by a probe: hook failure and `index.lock` (lead-1); other staged files kept in both.
- parallel work: not used here, because the command works on the notes paths only and Git's own index lock stops a second writer (probe with `index.lock`).
- repository: checked by a probe: a repo with no commits yet (unborn branch) commits fine. Submodules, nested checkouts, renames, long histories: not used here, because the code reads the status of fixed note paths only (`--no-renames`).
- system: not used here, because only Linux is available; the code uses `LC_ALL=C` and literal pathspecs.
- run started again or stopped: checked by a probe: after the hook failure, a second `navigate commit` committed the same edit.

## Not verified

- A real `git rebase` stop in the middle: only the handoff test and marker files were used. A second real rebase probe would confirm it.
- macOS and Windows: no such system here.
