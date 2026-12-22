# Handoff: B267, round 01

## Summary

`blt-loop navigate` and `blt-loop navigate load` now print one `Shared notes: not set` header line right after `Notes:` when project notes are ready, the loop file is valid, and shared notes are not set. The line names other projects' shared directories once each (filling `DIR` when there is one, or listing them under `other projects:` when there are two or more). The navigator role text, `loop/README.md`, snapshots, and CLI tests are updated.

## Changes

- `src/loop/config.rs:732`: added `LoopFile::other_shared_notes` to collect other projects' non-empty `shared` string paths from `navigator` (skipping `model`, the current project root, and `false`), normalized via `normalize_shared_dir` (`src/loop/config.rs:1366`) and deduplicated in sorted order.
- `src/loop/navigate.rs:2024`: added `Nav::shared_not_set_line` using `self.loop_name` and `crate::quote(..., false)` for directory paths.
- `src/loop/navigate.rs:2293`: in `Nav::print_start` (used by both `navigate` and `navigate load` when `show_start` is true), emit `shared_not_set_line()` right after `Notes:` when `self.state == State::Ready`, `self.loop_file.problems.is_empty()`, and `self.loop_file.shared_notes(&self.root)` is `SharedNotes::Missing`.
- `loop/roles/navigator.md:28`: replaced the missing-section / `config --show` text with: when the header says `Shared notes: not set`, offer shared notes in your first reply and ask the person before running `{{LOOP}} navigate shared DIR` or `{{LOOP}} navigate shared --no`.
- `loop/README.md:812`: documented the `Shared notes: not set` header line on start and load, including other projects' shared directories.
- `tests/snapshots/loop/navigate/start/expected.json`: updated role text in steps 0, 1, 3, 7, 8 and added the header line in steps 3 and 7 (step 8 has an invalid loop file so it has no line).
- `tests/snapshots/loop/navigate/place/expected.json`: updated role text and added the header line in step 4.
- `tests/cli.rs:79395`: added `loop_navigator_shared_not_set_header_line` covering missing notes, empty notes dir, invalid loop file, not set with 0 / 1 / 1-with-space / 2 other project dirs (with duplicates and `false`), refused, and set on both `navigate` and `navigate load`, plus role text checks.
- `tests/cli.rs:79515`: updated `loop_navigator_shared_setup_refusal_config_and_compatibility` to expect the header line on unset `start` and `load`, and no `Shared notes:` header line on refused and set `start` and `load`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Header line after `Notes:` when notes exist and shared notes are not set, on `navigate` and `navigate load` | `tests/cli.rs:79395` (`loop_navigator_shared_not_set_header_line`), `tests/cli.rs:79545` (`loop_navigator_shared_setup_refusal_config_and_compatibility`), `tests/snapshots/loop/navigate/start/expected.json` steps 3 and 7, `tests/snapshots/loop/navigate/place/expected.json` step 4 |
| No other project dirs uses `DIR` | `tests/cli.rs:79398` (`Shared notes: not set; ask the person (blt-loop navigate shared DIR or blt-loop navigate shared --no)`) for `start` and `load` |
| One other project dir fills `DIR` (deduplicated across `$HOME/.../` and `~/...`, ignores `model` and `false`; quotes spaces) | `tests/cli.rs:79449` (`~/shared-one`, count == 1 on `start` and `load`), `tests/cli.rs:79465` (`'~/my shared'`) |
| Two other project dirs named once each | `tests/cli.rs:79477` (`other projects: ~/shared-a, ~/shared-b`, each count == 1 on `start` and `load`) |
| No line when shared notes are set or refused | `tests/cli.rs:79497` (`start-refused`, `load-refused`), `tests/cli.rs:79506` (`start-set`, `load-set`), `tests/cli.rs:79578` |
| No line when notes missing, empty, or loop file invalid | `tests/cli.rs:79400`, `tests/cli.rs:79404`, `tests/cli.rs:79437`, `tests/snapshots/loop/navigate/start/expected.json` steps 0, 1, 8 |
| Role text says offer in first reply on header line; removes missing-section and `config --show` text | `loop/roles/navigator.md:28`, `tests/cli.rs:79421` (`!contains("config --show")`, `!contains("no shared section is shown")`) |
| Snapshots and documentation updated | `tests/snapshots/loop/navigate/start/expected.json`, `tests/snapshots/loop/navigate/place/expected.json`, `loop/README.md:812` |
| README gates pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet`, and Windows clippy target all exited 0 |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0 (1.65s)
- `cargo test --locked --quiet`: exit 0 (14 + 0 + 98 + 971 [1 ignored] + 23 + 0 + 0 passed; 0 failed)
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0 (5.80s)

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b267
Branch: b267-show-in-the-navigator-start-that-shared-notes-are-not-set
Fingerprint: HEAD 65db0df2aed01058364f0e6c4bd9a99519b473d1 diff 802ff2b2a517 untracked e69de29bb2d1
