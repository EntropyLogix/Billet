# Handoff: B247, round 04

## Summary

Completed D1-D5 from `.blt/docs/97838e214c/review/round-03/decision.md` and
nothing outside them. Fixed shared brainstorm listing labels (D1), made
`git_worktree` fail closed when Git cannot confirm a path is outside a
repository (D2), and added the requested regression tests for cross-notebook
conflicts and thread renumbering (D3), channel cursor/wait/text checks (D4),
and cruise output without shared notes (D5).

## Changes

- `src/loop/navigate/brainstorm.rs:667,677` passes `self.shared` to `row_line`
  for open and closed rows in `brainstorm_list`.
- `src/loop/navigate.rs:595-632` adds `git_not_repo` (exit 128 and stderr
  starting with `fatal: not a git repository`) and updates `git_worktree` to
  run Git with `LC_ALL=C` and return `true` on start failure or any nonzero
  status other than `git_not_repo`.
- `tests/cli.rs:75169` adds shared test helper `snapshot_tree`.
- `tests/cli.rs:75540-75599` adds
  `loop_navigator_shared_refuses_when_git_fails` (exit 128 dubious ownership,
  exit 1, second-probe `--is-inside-git-dir` exit 1, start failure via broken
  shebang, and normal outside-Git attach). Note: missing `git` on `PATH` stops
  earlier in `blt-loop` with `git is required but not installed`.
- `tests/cli.rs:75837-75904` extends
  `loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes` to save
  open and closed project and shared brainstorms, run the `Next:` command from
  `show brainstorm shared:ch.missing`, check `shared:` prefixes, and verify
  bare `brainstorm --history` stays project-only.
- `tests/cli.rs:76197-76322` extends
  `loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover`
  with bidirectional topic, chapter and brainstorm conflicts, bidirectional
  `move chapter` of `general`, byte-level unchanged checks for both notebooks,
  and a `T2` -> `T1` renumbering check after removing `T1`.
- `tests/cli.rs:76371-76390` and `tests/cli.rs:76701-76738` extend
  `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` with
  the `say` cursor write check, delete-cursor own-record skip and advance
  check, `inbox --wait` with an unread foreign record present, and empty,
  newline and control-character checks for `say` and `say --allow`.
- `tests/cli.rs:76916-76974` extends
  `loop_navigator_cruise_reads_shared_channel_and_wakes` to start, read stopped
  and read ended cruise runs with no `shared` key and with `shared: false`.
- `src/loop/navigate/channel.rs` remains an untracked product file from the
  B247 implementation (`blt-loop fingerprint` warning); keep it with the
  change when committing.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 fault reproduced before fix | `cargo test --locked --test cli loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes -- --exact --nocapture` failed at `tests/cli.rs:75888` printing `- brainstorm ch.idea` and `- brainstorm ch.closed-idea` without `shared:`. |
| D1 fix and case group | `src/loop/navigate/brainstorm.rs:667,677` and `tests/cli.rs:75837-75904`. Both open and closed shared rows carry `shared:`, `Next: blt-loop navigate brainstorm shared:--history` runs with exit 0, and bare `brainstorm --history` prints only project rows. |
| D2 fault reproduced before fix | `cargo test --locked --test cli loop_navigator_shared_refuses_when_git_fails -- --exact --nocapture` failed at `tests/cli.rs:75583` (`fake-git-128`): expected exit `Some(2)`, got `Some(0)`. |
| D2 fix and case group | `src/loop/navigate.rs:595-632` and `tests/cli.rs:75540-75599`. Covers exit 128 dubious ownership, exit 1, `--is-inside-git-dir` exit 1, and Git start failure (all exit 2, refusal + `Next:`, target absent, other repo and loop file unchanged), plus normal outside-Git attach (exit 0). |
| D3 conflicts, general move and renumbering | `tests/cli.rs:76197-76322`. Covers shared-to-project and project-to-shared topic, chapter and brainstorm conflicts, `move chapter` of `general` in both directions (all exit 2 and both notebooks byte-unchanged), and `shared:gap.T2` -> `local-gap.T1` with `thread_ids` updated. Mutant `src/loop/navigate/edits.rs:2183` (`let new_n = *old_n;`) failed at `tests/cli.rs:76302` (`gap_open.contains("T1 ")`, exit 101). |
| D4 cursor, wait and validation | `tests/cli.rs:76371-76390` and `tests/cli.rs:76701-76738`. Mutants tested against `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`: dropping `&& message.sender != sender` failed at `tests/cli.rs:76384` (`own message must not appear: ... from A one`, exit 101); dropping the `say` cursor write failed at `tests/cli.rs:76377` (`left: None, right: Some("1\n")`, exit 101); disabling `single_line` failed at `tests/cli.rs:76729` (`["say", "line1\nline2"]: left: Some(0), right: Some(2)`, exit 101). Skipping the first `with_unread` in `wait_unread` stayed exit 0; see `Disputed`. |
| D5 cruise compatibility | `tests/cli.rs:76916-76974`. Checks no `--- shared messages ---` and existing `Next:` output on start, stopped read and ended read for both unset `shared` and `shared: false`. Mutant adding `--- shared messages ---\n\n` in `SharedDir::Unset` (`src/loop/cruise.rs:497-501`) failed at `tests/cli.rs:76944` (exit 101). |

## Contract notes

- CA1: done. Unchanged from round 03; `loop_navigator_shared_setup_refusal_config_and_compatibility` verifies project start/load output plus named shared-directory refusal and `Next: blt-loop navigate shared DIR`, and both full test suites pass.
- CA2: done. Unchanged from round 03; `loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes` verifies project pause blocks project edits and cross-notebook project-side edits while shared edits and channel writes continue, and both full test suites pass.

## Checks run

- `cargo fmt --all` and `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked -- --quiet`: passed (exit 0): 14 lib, 0 blt bin, 80 blt-loop, 895 CLI (1 ignored), 23 loop_prompts, 0 test_paths, 0 doc-tests.
- `cargo +1.89 test --locked -- --quiet`: passed (exit 0): 14 lib, 0 blt bin, 80 blt-loop, 895 CLI (1 ignored), 23 loop_prompts, 0 test_paths, 0 doc-tests.
- `blt-loop fingerprint`: printed `warning: untracked src/loop/navigate/channel.rs is part of the handoff code` (expected for B247 before commit).

## Disputed

- D4 sub-check 3 mutant ("skipping the first `with_unread` in `wait_unread`"): removing the initial `with_unread` call in `src/loop/navigate/channel.rs:409-417` still exits 0 and passes `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`, because the polling loop immediately sleeps 50 ms, calls `has_unread` (returns `true`), and calls `with_unread`, which drains and prints `already-unread-wait` and exits 0. In black-box CLI tests, skipping the initial call only adds a 50 ms delay; asserting a `< 50 ms` subprocess wall time would be flaky. The test verifies the observable contract (prints the unread foreign record, exits 0, and advances the cursor).

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b247
Branch: b247-share-navigator-notes-and-a-message-channel-between-projects
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 1890fb6a2f43 untracked 1b35184ed01e
