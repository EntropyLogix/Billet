# Audit: B194, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` from `blt-loop audit B194`: matches the handoff (HEAD 09ea424e304ddb843eea1e0aeec7f168261de2d4 diff 97cc48e37310 untracked e69de29bb2d1). Read as `git diff HEAD` in `/config/workspace/Billet-b194`: 4 changed files, no untracked files. After the audit, `git status --short` has the same 4 files.

## Findings

### lead-1 (P2) No test for a declared topic file when the `topics/` folder is missing

- Kind: normal use
- Where: `src/loop/navigate/model.rs:1163`, `tests/cli.rs:45200`
- Problem: The contract says "Other missing files keep today's behaviour": when `index.md` declares a topic and its `.md` file is missing, the command must refuse. The code does that when `topics/` is missing (probe: after `topic general.plan` and removing `.navigator/topics`, `show chapter general` exits 2 and names `topics/plan.md`). No test covers this branch. Mutant M5 (the loop over `declared` runs only when `exists(&tdir)`) accepts the command with exit 0 and passes `loop_navigator_opens_notes_without_empty_topics_folders`, `loop_navigator_refuses_topics_that_is_not_a_plain_folder`, `loop_navigator_setup_refuses_foreign_notes_files` and `loop_navigator_chapters_git_and_foreign_files`.
- Reproduce: in a copy, wrap the `for name in &declared` loop at `src/loop/navigate/model.rs:1163` in `if exists(&tdir) { ... }`; run `cargo test --locked --test cli` on the four tests above: all pass. Probe: make notes, run `topic general.plan`, remove `.navigator/topics`, run `show chapter general`: the mutant exits 0.
- Expected: a test where `index.md` declares a topic and the `topics/` folder is missing: the command refuses with the foreign-file message and the notes do not change. It fails with M5.

### lead-2 (P2) No test for a symlink `topics` path

- Kind: rare system
- Where: `src/loop/navigate.rs:592`, `src/loop/navigate.rs:1451`, `src/loop/navigate/model.rs:1005`, `src/loop/navigate/model.rs:1151`, `tests/cli.rs:45279`
- Problem: The contract says "A `topics` that exists and is not a plain folder is still refused as today." The code refuses a plain file, a symlink to a folder, a symlink to a file and a dangling symlink in `general` and in a chapter (probe). The test at `tests/cli.rs:45279` covers only a plain file, and no navigator test uses a symlink `topics` (grep). Mutant M6 (the `topics` checks use `is_dir` instead of `plain_dir`) opens a symlink to an empty folder with exit 0 and passes both new tests.
- Reproduce: in a copy, replace `plain_dir` with `is_dir` for the four `topics` checks (and import `is_dir` in `model.rs`); run `cargo test --locked --test cli` on `loop_navigator_refuses_topics_that_is_not_a_plain_folder` and `loop_navigator_opens_notes_without_empty_topics_folders`: both pass. Probe with a symlink `topics` that points to a folder: `navigate` exits 0.
- Expected: a test with `topics` as a symlink to a folder in `general` and in a chapter: the command refuses with the foreign-file message and the notes do not change. It fails with M6.

## Verified claims

- "A missing `topics/` folder in `general` or in a chapter means no topics": code at `src/loop/navigate.rs:600`, `:1451`, `src/loop/navigate/model.rs:1003`, `:1149`; both new tests pass. Mutant M1 (revert the missing-folder branch in `model::load` to `!plain_dir`): caught by `loop_navigator_opens_notes_without_empty_topics_folders` (`tests/cli.rs:44992`, exit 2 names `topics`).
- "Every `navigate` command works on such notes; a command that writes a topic makes the folder": probe on two copies, one with empty `topics/` folders and one with all of them removed, compared output and the full file/directory tree. Ran start, use, show chapter, show topic, find, close/reopen chapter, topic, decide, open, done, close/reopen topic, close/reopen/remove decision, move decision, rename topic, move topic, close/reopen/rename chapter, pause, resume, remove topic, rename chapter and remove chapter with missing `topics/`; all matched. Mutants: M2 (drop `need_topics_dir` in `write_topic`) caught on `topic general.plan`; M3 (drop it in `move_topic`) caught on `move general.plan billing`.
- "A `topics` that exists and is not a plain folder is still refused as today": probe with a plain file, symlink to folder, symlink to file and dangling symlink in `general` and in a chapter: all commands exit 2 with "was not made by blt-loop", no files change. New refusal test passes. Mutant M4 (accept non-plain `topics` as empty everywhere): caught by `loop_navigator_refuses_topics_that_is_not_a_plain_folder`. Mutant M6 (accept symlink via `is_dir`): not caught, see lead-2.
- "Other missing files keep today's behaviour": probe: missing `index.md`, missing `open.md`, and a missing declared topic file with its folder present or missing all exit 2 with the foreign-file message and no file change. Mutant M5 skips the declared topic check when `topics/` is missing: not caught, see lead-1.
- Gates (run by me in the worktree): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet`: all ok, 14 + 62 + 658 + 23 passed, 1 ignored, 0 failed; `cargo +1.89 test --locked --quiet`: same result, exit 0. The two named tests pass.
- Handoff "Contract notes: None": the handoff has no Contract notes IDs. Nothing to check.
- Mutants (copy in `/tmp/opencode/b194-mutants`, deleted after; each mutant ran only the tests for its point):
  - M1, CP "missing `topics/` means no topics": caught by `loop_navigator_opens_notes_without_empty_topics_folders`.
  - M2, CP "a write makes `topics/`": caught by `loop_navigator_opens_notes_without_empty_topics_folders`.
  - M3, CP "a move makes `topics/`": caught by `loop_navigator_opens_notes_without_empty_topics_folders`.
  - M4, CP "non-plain `topics` refused": caught by `loop_navigator_refuses_topics_that_is_not_a_plain_folder`.
  - M5, CP "other missing files keep their behaviour": not caught, lead-1.
  - M6, CP "non-plain `topics` refused" (symlink subcase): not caught, lead-2.
- First-round cases:
  - files: `checked by a probe` — missing, unreadable, not made by the tool and empty `topics/` folders. Missing empty folders work; missing `index.md`, `open.md` and declared topic files are refused; unreadable `topics/` fails at recovery with no change (existing behaviour); a foreign `.md` file in `topics/` is refused and a `.txt` file is ignored; an existing empty `topics/` folder gives the same output and tree as a missing one.
  - a tool or command failing in the middle of a change: `checked by a probe` — with the fault library, fail publishing `chapters/auth/index.md` after the new `topics/` folder and topic file were created: exit 2, exact tree restored, folder removed, no leftovers or journal. Locked chapter folder for `topic` and for `move` into missing destination `topics/`: exit 2, tree unchanged, no leftovers.
  - parallel work: `checked by a probe` — two `topic` calls on one notes path with a missing chapter `topics/` folder serialize on the lock; both succeed and both topic files exist, no leftovers. Other loops, other issues changing main: `not used here, because` the change is only navigator notes layout and has no branch or main integration.
  - repository: `checked by a probe` — a real `git clone` drops the empty chapter `topics/` folder; `navigate`, `show chapter`, `topic`, and `navigate commit` work in the clone and commit the new files. Renames and moves (topic, chapter, decision, thread) with missing folders matched paired notes. Submodules, nested checkouts, long histories: `not used here, because` the change touches no git discovery, submodule or history code; the full suite runs the existing tests for these.
  - the system: another OS, another git version, long paths, a file system that ignores letter case: `not used here, because` the change adds no OS, git-version, path-length or case-fold logic and uses the existing `exists`/`plain_dir` helpers.
  - a run started again or stopped in the middle: `checked by a probe` — kill the process while paused after the new `topics/` folder and topic file exist, before publishing `index.md`; the next command recovers to the exact prior tree with no journal or leftovers, for both `topic` and `move`. Then the command succeeds.

## Not verified

- macOS and Windows: not run here. The new tests are `#[cfg(unix)]` and skip there. Run the gates on those systems to confirm.
- Case-insensitive file systems and long paths: not run. Use a probe there to confirm.
