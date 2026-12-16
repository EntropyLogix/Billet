# Handoff: B152, round 01

## Summary

Adds four `loop_closer_conflict_*` tests in `tests/cli.rs` for paths with three or more parts in the ignored-files check. No production code changed. `loop/bin/loop` was removed in commit 6327637; the same path cuts are in `src/loop/close/conflict.rs` (`strip_last_segment`).

## Changes

- `tests/cli.rs:17421` `loop_closer_conflict_keeps_ignored_path_with_three_parts_under_an_upstream_file`: ignored `a/b/c`, upstream file `a/b`; covers `loop/bin/loop:2339` (`src/loop/close/conflict.rs:378`, ignored-path scan).
- `tests/cli.rs:17622` `loop_closer_conflict_retry_keeps_ignored_path_in_a_nested_moved_directory`: moved `old/personal.cache`, target `a/b/old.txt`, ignored `a/b/personal.cache`; covers `loop/bin/loop:2350` (`src/loop/close/conflict.rs:408`, added-path loop).
- `tests/cli.rs:17659` `loop_closer_conflict_retry_keeps_ignored_path_after_a_three_part_source_move`: deleted `a/b/old.txt`, added `a/b/elsewhere.txt`, ignored `a/elsewhere.txt`; covers `loop/bin/loop:2354` (`src/loop/close/conflict.rs:415`, deleted-path loop).
- `tests/cli.rs:17695` `loop_closer_conflict_retry_keeps_ignored_path_for_a_three_part_added_move`: deleted `a/b/old.txt`, added `a/b/personal.cache`, ignored `personal.cache`; covers `loop/bin/loop:2361` (`src/loop/close/conflict.rs:424`, moved-path source loop).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Tests cover the four path cuts | `git diff --name-only` shows only `tests/cli.rs`; the four tests above pass in the full run |
| Mutant `:2339` (`conflict.rs:378`) | Temporary first-slash cut at line 378; `cargo test --locked -q --test cli loop_closer_conflict_keeps_ignored_path_with_three_parts_under_an_upstream_file`: FAILED, 0 passed, 1 failed; source reverted |
| Mutant `:2350` (`conflict.rs:408`) | Temporary first-slash cut at line 408; `cargo test --locked -q --test cli loop_closer_conflict_retry_keeps_ignored_path_in_a_nested_moved_directory`: FAILED, 0 passed, 1 failed; source reverted |
| Mutant `:2354` (`conflict.rs:415`) | Temporary first-slash cut at line 415; `cargo test --locked -q --test cli loop_closer_conflict_retry_keeps_ignored_path_after_a_three_part_source_move`: FAILED, 0 passed, 1 failed; source reverted |
| Mutant `:2361` (`conflict.rs:424`) | Temporary first-slash cut at line 424; `cargo test --locked -q --test cli loop_closer_conflict_retry_keeps_ignored_path_for_a_three_part_added_move`: FAILED, 0 passed, 1 failed; source reverted |
| New tests pass on the real code | `cargo test --locked -q`: 14 passed, 45 passed, 497 passed and 1 ignored, 22 passed; 0 failed |
| Gates | `cargo fmt --check`: pass; `cargo clippy --locked --all-targets -- -D warnings`: pass; `cargo test --locked -q`: pass |

## Contract notes

None in the header.

## Checks run

- `cargo fmt`: ok.
- `cargo fmt --check`: ok.
- `cargo clippy --locked --all-targets -- -D warnings`: ok.
- `cargo test --locked -q`: lib 14 passed; 45 passed; cli 497 passed, 1 ignored; 22 passed; 0 failed.

## Disputed

None. `loop/bin/loop` is named by the contract but was removed in commit 6327637 before this work; the tests cover its Rust equivalent in `src/loop/close/conflict.rs`.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b152
Branch: b152-closer-tests-catch-a-change-of-meaning-in-the-path-cuts-of-the-ignored-files-check
Fingerprint: HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff b3b8198c7350 untracked e69de29bb2d1
Change: 5a33e345708dda1b0fc40aac99dc35e6ac6ecc83
Change base: b19c6a7374664ee89cd2dd25374d0a289cf2ea87
Change tree: 413c7d1aa11c5d730cbc00932990d51acc83a5a4
