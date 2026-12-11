# Audit: B129, round 26 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 3ed030cb21f0, diff b637f11b6e37,
untracked ce7b21e26acf). `blt-loop fingerprint` in the worktree after the
audit gives the same line. Diff read against the stage 6 commit `3ed030c`
(QB), with the new files `src/loop/close.rs`, `src/loop/close/*.rs` and
`tests/golden/loop/close/**`.

## Findings

### lead-1 (P2) The main closer takes a `Worktree:` path that 1.5.0 refuses

- Kind: normal use
- Where: `src/loop/close.rs:513` (`self.main = git::absolute(&self.worktree_path)`);
  1.5.0 `loop/bin/loop` line 3078 and `check_registry` (line 2068):
  `MAIN=$WORKTREE` as written in the handoff, then compared with the real
  top folder.
- Problem: in main mode Rust makes the handoff path real before the
  registry check and before `Main:`. 1.5.0 keeps the path as written. When
  `Worktree:` names the main checkout by another spelling (a last `/`, or
  a symlink, as `/tmp` -> `/private/tmp` on macOS), 1.5.0 refuses with
  exit 2 and writes nothing; Rust exits 0, prints the closer role and
  writes `Change:` and `File:` lines into the handoff. This is not one of
  E1-E6.
- Reproduce: in a scratch copy, two new recorded cases made from
  `close/main` with only call 0: (a) handoff line
  `Worktree: ${CASE}/work/`; (b) handoff line `Worktree: ${CASE}/link`
  and setup step `{"symlink": "link", "target": "work"}`. The recorder
  (`git archive v1.5.0`) saved status 2 and
  `blt-loop: the registry <case>/work/.blt (found from the current directory; BLT_DIR is not set) is not in the repository of the main checkout <case>/work/, so the closer cannot commit it.`
  (for (b): `... main checkout <case>/link, ...`). The hand-off replay
  gave status 0, the closer text with `Main:  <case>/work`, and a changed
  handoff file.
- Expected: same bytes, exit code and files as 1.5.0 for these paths, and
  a recorded case for each (the symlink one Unix only).

### lead-2 (P2) The new close goldens depend on files that Git writes in `.git`

- Kind: rare system
- Where: `tests/golden/loop/close/{branch,branch-empty,branch-gates,conflict,gitlink,main,main-empty,main-gates}/expected.json`;
  `tests/loop_golden/sandbox.rs:368,380` (`skip_git_internal` leaves out
  only `objects` and `index`).
- Problem: the expected files list Git's own files: `work/.git/logs/HEAD`,
  `logs/refs/heads/*`, `refs/heads/*`, `packed-refs`, `COMMIT_EDITMSG`,
  `worktrees/code/{HEAD,ORIG_HEAD,AUTO_MERGE,MERGE_MSG,REBASE_HEAD}` and 15
  files of `worktrees/code/rebase-merge/`. Which of these files exist and
  what they hold depends on the Git version. The navigator note of
  2026-12-11 14:07:57 says CI run 48765233015 failed on ubuntu and macOS
  for this kind of dependency in `dev/worktree`, and that goldens must not
  depend on Git folders inside `.git`. The close cases break the same
  rule. Files that blt-loop writes there itself
  (`loop-close-conflict-*`, `loop-close-gates-*`,
  `loop-close-main-gates-*`, `*.gitlink`) are the tool's output and are
  fine.
- Reproduce: `grep -oh '"[^"]*\.git/[^"]*": {' tests/golden/loop/close/*/expected.json | sort | uniq -c`
  (read, Git 2.43 here; no other Git version on this machine).
- Expected: the goldens compare only what blt-loop writes and what the
  case needs (refs and commits through the named tokens, the loop state
  files), not Git's own state files, so they pass with the Git of each CI
  system.

### lead-3 (P1) The red CI of the stage 6 commit is not fixed

- Kind: rare system
- Where: `tests/golden/loop/dev/worktree/expected.json` and `recipe.json`
  (setup step 49).
- Problem: by the navigator note of 2026-12-11 14:07:57, CI run
  48765233015 on `3ed030c` is red on all 3 systems, only in
  `dev/worktree`, and the fix is a change of this decision. This round
  changed nothing there: `git diff 3ed030c --stat -- tests/golden/loop/dev`
  is empty; `expected.json` still lists 24 paths under
  `work/.git/worktrees/work-b1*` (newer Git also makes a `refs` folder
  there); setup step 49 is still `{"symlink": "work-b17", "target": "gone-dir"}`
  in a case with no `unix_only`, and the harness refuses a symlink step on
  Windows (`tests/loop_golden.rs:230`).
- Reproduce: the commands above; CI run 48765233015 (from the note; the
  lead runs no CI, note of 05:08:03).
- Expected: `dev/worktree` does not depend on Git's folders inside `.git`,
  and its symlink part runs only on Unix (G5), so the case passes on
  ubuntu, macOS and Windows CI.

### lead-4 (P2) No test catches `--finish` on an uncommitted archive

- Kind: normal use
- Where: `src/loop/close.rs:1129`.
- Problem: mutant M12 below changes
  `"committed" | "uncommitted" => return Err(finish_archived(ctx))` to
  `"committed" => ...`. All close goldens and all loop tests of
  `tests/cli.rs` pass with it. The next check (a changed `summary.md`)
  does not cover an archive whose `summary.md` is committed but whose
  other changes (for example the removed documents) are not.
- Reproduce: in a scratch copy, apply the mutant, then
  `cargo test --locked -q --test loop_golden loop_goldens -- --exact`
  (close cases) and `cargo test --locked -q --test cli loop_`: both pass.
- Expected: a recorded case where `close ID --finish` runs on a closed
  issue in the archive state `uncommitted` with a committed `summary.md`,
  with the 1.5.0 refusal `... is archived or being archived: close --finish does not change it.`

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --check` 0;
  `cargo clippy --locked -q --all-targets -- -D warnings` 0;
  `cargo test --locked -q` 0 (442 CLI tests and all goldens);
  `cargo +1.89 test --locked -q` 0;
  `cargo clippy --locked -q --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings` 0.
- Previous decision D1 of round 25 (stage 7): close and its six internal
  forms are ported; the shell hands off `close` with 0 arguments, one ID
  that is not a closed issue with an uncommitted archive, and every
  internal form (`git diff 3ed030c -- loop/bin/loop`, only the `close)`
  branch). Multi-ID close and archive close stay in the shell
  (`archive-routing` case). 14 recorded cases, all `source: recorded`, no
  written case (read). The required failure-and-retry tests exist and
  pass: `loop_closer_finish_stops_on_failed_step_and_resumes` (git),
  `loop_closer_second_finish_adds_no_second_code_commits_note` (blt
  close), `loop_closer_rebase_stops_on_git_failure_and_retries` (compares
  shell and Rust bytes), `loop_closer_conflict_with_approval_finishes_and_records_fix`
  (`--finish-conflict`). The `Closer` harness sets `BLT_LOOP_RUST`
  (`tests/cli.rs:10238`).
- Code read against 1.5.0: `role_close`, `close_checks`, `finish_run`,
  `commit_issue_files`, argument parsing of `close_finish`,
  `close_rebase`, `close_gate_command`, `save_gate_state`,
  `main_gates_passed`, `main_gate_status`, and the ignored-path check
  (awk vs `ignored_paths_safe`): same rules, except lead-1.
- First-round cases:
  - files missing, unreadable, not made by the tool, empty: checked by a
    probe. An empty `loop-close-conflict-*` file (1.5.0: exit 2, no
    text) and a main gate file with the text `x` give the 1.5.0 bytes in
    Rust (recorded scratch cases). Missing handoff lines and decision:
    `close/mismatch`, `close/refusals`.
  - a tool failing in the middle of a change: checked by the CLI tests
    above (branch lock, pre-rebase hook, locked worktree, index lock,
    failed `blt close`); the real index stays as it was.
  - parallel work: `loop_closer_finish_commits_only_issue_files_on_branch_and_main`
    and `loop_closer_refuses_when_main_absorbs_part_of_the_change`
    (main moved); passed in the full run.
  - the repository: gitlinks by `close/gitlink` and the gitlink CLI
    tests; renames off (`--no-renames` as in 1.5.0, read); a registry in
    a subfolder by `loop_closer_commits_a_registry_in_a_subdirectory`.
  - the system: another path spelling checked by a probe (lead-1);
    another Git version gives lead-2; letter case folding read only (ASCII
    lower case as awk with `LC_ALL=C`); macOS and Windows not used here
    (no CI by the note of 05:08:03).
  - a run started again or stopped: the retry tests above; M4 and the
    step tests.
- Mutants (scratch copy; close goldens and `cargo test --test cli loop_clos`):
  - M1 start step 2 in place of 3: caught (goldens, CLI).
  - M2 finish without the not-merged refusal: caught.
  - M3 main finish without `run again` refusal: caught.
  - M4 second code note: caught (CLI).
  - M5 main gate byte state not compared: caught (CLI).
  - M6 ignored path at risk not reported: caught (CLI).
  - M7 commit subject never `Close`: caught.
  - M8 closed and unmerged accepted: caught (CLI).
  - M9 all steps shown: caught.
  - M10 worktree not removed: caught.
  - M11 registry check off: caught.
  - M12 finish on an uncommitted archive: NOT caught (lead-4).
  - M13 gitlink in the unmerged index missed: caught (CLI).
  - M14 any approval key taken: caught.
  - M15 no "registry files are committed" refusal: caught.
  - M16 gate check token not compared: caught (golden `main-gates`).

## Not verified

- macOS and Windows runs of the new close goldens (Git version and paths
  there); the person's CI after the stage commit would show it.
- The dev's note that scratch cleanup removed old ignored files in
  `tmp/` (for example `tmp/ci-win.log`): not a code matter; no tracked
  file changed (`git status` read).
