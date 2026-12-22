# Handoff: B264, round 02

## Summary

Round 02 fixes the stale-scope rework. Directory locks keep a stable
directory identity, stale recovery returns to setup retry, and loop settings
are reread before a retry writes. Duplicate stale checks requested by D2 were
removed.

## Changes

- `DirLock` stores device and inode on Unix and a Windows file ID from a
  directory handle with backup semantics and all sharing flags. `Scope` uses
  that identity for `current_dir`, held-scope aliases, and acquisition retry.
- `recover_loop`, `recover_referenced`, and `replay` preserve journals and
  return to the retry boundary when a scope is stale.
- `talk`, `shared`, and the outer setup loop retry with a fresh scope and a
  fresh `loop.json` read. The write path drops a stale pin and temporary file
  before retrying.
- Removed duplicate checks from `Scope::alias` and the four navigator paths
  listed in D2.
- Added Linux GNU CLI coverage for a stale loop-setting write paused before
  the rename, plus the existing replacement and concurrent shared setup
  regressions. Added cross-platform unit coverage for recovery and replay
  stale guards.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Directory identity and replacement | `src/loop/navigate/batch.rs:257-313,474-478`; `scope_rejects_a_directory_recreated_at_the_same_path` at `src/loop/navigate/batch.rs:2242-2264` passes. |
| Selection and lock retry | `Scope::open` at `src/loop/navigate/batch.rs:534-574` retries `NotFound` and `NotADirectory`; `loop_navigator_shared_retries_when_selected_config_dir_disappears` at `tests/cli.rs:80149-80224` passes. |
| Loop-setting stale write | `write_loop_setting_pinned` at `src/loop/navigate.rs:1621-1675`; `loop_navigator_talk_reloads_settings_after_replaced_config_dir_before_rename` at `tests/cli.rs:80098-80147` passes and asserts both projects' settings. The test fails with M4a and M4b mutants in an isolated copy with `cargo test --locked --quiet --test cli loop_navigator_talk_reloads_settings_after_replaced_config_dir_before_rename -- --exact`, exiting 101 with `cannot write .../loop.json`. |
| Recovery retry guards | `recover_loop` and `recover_referenced` at `src/loop/navigate/batch.rs:797-863`; `recover_loop_retries_when_its_directory_is_replaced` and `recover_referenced_retries_when_its_directory_is_replaced` at `src/loop/navigate/batch.rs:2267-2298` pass. Removing both guards made both tests fail with an assertion failure. |
| Replay held-scope guard | `replay` at `src/loop/navigate/batch.rs:1270-1303`; `replay_leaves_a_journal_when_the_held_settings_scope_is_replaced` at `src/loop/navigate/batch.rs:2300-2321` passes. Removing the held-scope guard made it fail with an assertion failure. |
| Replay referenced-scope guard | `replay` stale arm at `src/loop/navigate/batch.rs:1285-1300`; `replay_leaves_a_journal_when_referenced_settings_scope_is_stale` at `src/loop/navigate/batch.rs:2323-2341` passes. Removing the stale arm made it fail with an assertion failure. |
| D2 duplicate checks | `Scope::alias` now only constructs the alias at `src/loop/navigate/batch.rs:488-495`; redundant navigator checks are absent at the four D2 paths. `cargo test --locked --quiet --test cli loop_navigator_` passed 115 tests. |
| Recovery and journal cleanup | The replacement and concurrent shared setup regressions assert exit code 0, both navigator settings, the shared index, and no navigator journals. The full suite passed. |

## Contract notes

No `Contract notes:` IDs were listed in the role header.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
- `cargo clippy --locked --quiet --all-targets --target x86_64-pc-windows-msvc -- -D warnings` passed.
- `cargo test --locked --quiet` passed: 968 tests passed, 1 ignored, and all other targets passed.
- `cargo test --locked --quiet --test cli loop_navigator_` passed: 115 tests passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b264
Branch: b264-keep-navigator-locks-valid-when-their-directory-is-deleted-or-made-again
Fingerprint: HEAD f2e230af5255834c119248637fe3d30c8cb64d2b diff 8f0ab023c32e untracked e69de29bb2d1
