# Handoff: B194, round 02

## Summary

Added the tests for D1 and D2 from the round-01 decision. The production code is the same as in round 01.

## Changes

- `tests/cli.rs`: add `loop_navigator_refuses_declared_topic_without_topics_folder` for D1. It checks a declared topic file when its `topics/` folder is missing, in `general` and in a chapter.
- `tests/cli.rs`: extend `loop_navigator_refuses_topics_that_is_not_a_plain_folder` for D2. It checks `topics` as a symlink to a folder, in `general` and in a chapter.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Missing `topics/` in `general` or a chapter means no topics | `src/loop/navigate.rs:600`, `src/loop/navigate.rs:1451`, `src/loop/navigate/model.rs:1003`, `src/loop/navigate/model.rs:1149`; `tests/cli.rs:45200` (`cargo test --locked --test cli loop_navigator_opens_notes_without_empty_topics_folders --quiet`: 1 passed). |
| Every `navigate` command works on such notes; a topic write makes the folder | `tests/cli.rs:45200` compares output and files with notes that kept the folders for start, find, show, use, topic, decide, open, done and move; `src/loop/navigate/edits.rs:166`, `src/loop/navigate/edits.rs:175`, `src/loop/navigate/edits.rs:1342`. |
| Existing `topics` that is not a plain folder is refused | `src/loop/navigate.rs:592`, `src/loop/navigate.rs:1451`, `src/loop/navigate/model.rs:1005`, `src/loop/navigate/model.rs:1151`; `tests/cli.rs:45279` covers a plain file and, at `tests/cli.rs:45327` and `tests/cli.rs:45346`, a symlink to a folder. |
| Other missing files keep today's behaviour | `src/loop/navigate.rs:600` still requires `index.md` and `open.md`; `src/loop/navigate/model.rs:1163` still checks declared topic files. `tests/cli.rs:45374` checks a missing declared topic file when `topics/` is missing in `general` and in a chapter. |
| D1: declared topic file with missing `topics/` is refused and notes do not change | `tests/cli.rs:45374` (`cargo test --locked --test cli loop_navigator_refuses_declared_topic_without_topics_folder --quiet`: 1 passed). It runs `[]`, `show chapter general`, `topic other` and `show chapter auth`, `use auth`, `topic auth.other`; it checks the foreign-file error for `topics/plan.md` and `chapters/auth/topics/plan.md` and checks the notes tree before and after. Mutant M5 (the declared check runs only when `exists(&tdir)`) failed this test with exit code `Some(0)` instead of `Some(2)` in a temporary copy. |
| D2: symlink `topics` path is refused and notes do not change | `tests/cli.rs:45327`, `tests/cli.rs:45346` in `loop_navigator_refuses_topics_that_is_not_a_plain_folder` (`cargo test --locked --test cli loop_navigator_refuses_topics_that_is_not_a_plain_folder --quiet`: 1 passed). It checks the foreign-file error for a symlink `topics` to a folder in `general` and in a chapter and checks the notes tree before and after. Mutant M6 (`is_dir` replaces `plain_dir` for the `topics` checks) failed this test with exit code `Some(0)` instead of `Some(2)` in a temporary copy. |
| Gates from README pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` all passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: 14 + 62 + 659 + 23 passed, 1 ignored; 0 failed. One test added, one test extended.
- `cargo +1.89 test --locked --quiet`: 14 + 62 + 659 + 23 passed, 1 ignored; 0 failed.
- Mutants M5 and M6: both fail the new or extended test as required. Temporary copies deleted after the check.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b194
Branch: b194-open-navigator-notes-that-lost-empty-topics-folders
Fingerprint: HEAD 09ea424e304ddb843eea1e0aeec7f168261de2d4 diff 6d2d009ddd07 untracked e69de29bb2d1
Change: b905e0a1d1b81c110513da0750cb16c3a340c109
Change base: 09ea424e304ddb843eea1e0aeec7f168261de2d4
Change tree: b3a4bf44ae3ae76c27da786b87ca9d4c3ba5f1f1
