# Audit: B194, round 02 (lead)

## Verdict

accepted

## Code state

`Code:` from `blt-loop audit B194`: matches the handoff (HEAD 09ea424e304ddb843eea1e0aeec7f168261de2d4 diff 6d2d009ddd07 untracked e69de29bb2d1). Read as `git diff HEAD` in `/config/workspace/Billet-b194`: 4 changed files, no untracked files. After the audit, `git status --short` has the same 4 files. The `src/` diff matches the round-01 audit lines; production code is the same as in round 01.

## Findings

None.

## Verified claims

- Previous decision D1: done. `tests/cli.rs:45374` `loop_navigator_refuses_declared_topic_without_topics_folder` runs `[]`, `show chapter general`, `topic other` and `show chapter auth`, `use auth`, `topic auth.other`; it checks the foreign-file error for `topics/plan.md` and `chapters/auth/topics/plan.md` and compares the notes tree before and after. The test passes. Mutant M5 (the loop over `declared` runs only when `exists(&tdir)`) fails the test with `left: Some(0)` and `right: Some(2)` in a temporary copy.
- Previous decision D2: done. `tests/cli.rs:45327` and `tests/cli.rs:45346` in `loop_navigator_refuses_topics_that_is_not_a_plain_folder` make a symlink `topics` to a folder in `general` and in a chapter, check the foreign-file error and compare the notes tree before and after. The test passes. Mutant M6 (`is_dir` replaces `plain_dir` for the `topics` checks at `src/loop/navigate.rs:592`, `:600`, `:1166`, `:1451` and `src/loop/navigate/model.rs:1005`, `:1151`) fails the test with `left: Some(0)` and `right: Some(2)` in a temporary copy.
- "Missing `topics/` in `general` or a chapter means no topics": code at `src/loop/navigate.rs:600`, `:1451`, `src/loop/navigate/model.rs:1003`, `:1149`; `loop_navigator_opens_notes_without_empty_topics_folders` passes.
- "Every `navigate` command works on such notes; a topic write makes the folder": `tests/cli.rs:45200` runs start, find, show, use, topic, decide, open, done and move on notes without the folders and compares output and files with notes that kept them; folder creation is at `src/loop/navigate/edits.rs:166`, `:175`, `:1342`. The test passes.
- "Existing `topics` that is not a plain folder is refused": code at `src/loop/navigate.rs:592`, `:1451`, `src/loop/navigate/model.rs:1005`, `:1151`; `loop_navigator_refuses_topics_that_is_not_a_plain_folder` covers a plain file in `general` and in a chapter, and a symlink to a folder in `general` (`tests/cli.rs:45327`) and in a chapter (`tests/cli.rs:45346`). The test passes.
- "Other missing files keep today's behaviour": `src/loop/navigate.rs:600` still requires `index.md` and `open.md`; `src/loop/navigate/model.rs:1163` still checks declared topic files; the D1 test covers a missing declared topic file when `topics/` is missing in `general` and in a chapter.
- Handoff "Contract notes: None": no Contract notes IDs to check.
- Gates from README (run in the worktree): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet`: 14 + 62 + 659 + 23 passed, 1 ignored, 0 failed, exit 0; `cargo +1.89 test --locked --quiet`: same counts, exit 0. The three navigator tests named in the handoff pass.
- Mutants made in `/tmp/opencode/b194-mutants-round02` (deleted after):
  - M5 for the declared-topic check: caught by `loop_navigator_refuses_declared_topic_without_topics_folder`.
  - M6 for the symlink `topics` check: caught by `loop_navigator_refuses_topics_that_is_not_a_plain_folder`.
  - Other behaviour points: no new mutant, because round 02 changed neither their tests nor their production code; round 01 caught them with M1-M4.

## Not verified

- macOS and Windows: not run here. The new and extended navigator tests are `#[cfg(unix)]` and skip there.
