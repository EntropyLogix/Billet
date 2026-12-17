# Handoff: B194, round 01

## Summary

Navigator notes without an empty `topics/` folder now open and work with no topics. A write that adds a topic makes the folder in the same batch.

## Changes

- `src/loop/navigate.rs`: layout and chapter summary accept a missing `topics/` folder and still refuse an existing one that is not a plain folder.
- `src/loop/navigate/model.rs`: `load` and `scan` treat a missing `topics/` folder as no topics and refuse a non-plain `topics` path.
- `src/loop/navigate/edits.rs`: topic writes and topic moves make a missing `topics/` folder with `mkdir_p` in the batch.
- `tests/cli.rs`: add tests for notes without empty topics folders and for a `topics` plain file.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Missing `topics/` in `general` or a chapter means no topics | `src/loop/navigate.rs:600`, `src/loop/navigate.rs:1451`; `src/loop/navigate/model.rs:1003`, `src/loop/navigate/model.rs:1149`; `tests/cli.rs:45200` (`cargo test --locked --test cli loop_navigator_opens_notes_without_empty_topics_folders`: 1 passed). |
| Every `navigate` command works on such notes; a topic write makes the folder | `tests/cli.rs:45200` runs start, find, show, use, topic, decide, open, done, move and compares output and files with notes that kept the folders; `src/loop/navigate/edits.rs:166`, `src/loop/navigate/edits.rs:174`, `src/loop/navigate/edits.rs:1342`. |
| Existing `topics` that is not a plain folder is refused | `src/loop/navigate.rs:592`, `src/loop/navigate.rs:1451`; `src/loop/navigate/model.rs:1005`, `src/loop/navigate/model.rs:1151`; `tests/cli.rs:45279` (`cargo test --locked --test cli loop_navigator_refuses_topics_that_is_not_a_plain_folder`: 1 passed). |
| Other missing files keep today's behaviour | `src/loop/navigate.rs:600` still requires `index.md` and `open.md`; `src/loop/navigate/model.rs` still requires index, open and declared topic files. Full `cargo test --locked` and `cargo +1.89 test --locked` pass. |
| Gates from README pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` and `cargo +1.89 test --locked` all passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked`: 14 + 62 + 658 + 23 passed, 1 ignored; 0 failed. 2 new tests added.
- `cargo +1.89 test --locked`: 14 + 62 + 658 + 23 passed, 1 ignored; 0 failed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b194
Branch: b194-open-navigator-notes-that-lost-empty-topics-folders
Fingerprint: HEAD 09ea424e304ddb843eea1e0aeec7f168261de2d4 diff 97cc48e37310 untracked e69de29bb2d1
