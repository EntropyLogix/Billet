# Handoff: B261, round 02

## Summary

`navigate place DIR` now retries with a fresh loop file lock and fresh `loop.json` read when notes recovery removes the lock directory. Retries in `shared` and `place` also keep the project root and `blt` directory from the first lookup, so they succeed when recovery removes the current directory.

## Changes

- `src/loop/navigate.rs:720` renames `SharedSetup` to `Setup` for both `shared` and `place`.
- `src/loop/navigate.rs:1667` adds `Nav::settings_stale`, which returns `true` only when `self.settings` is `Some` and `!settings.current_dir()`. Leaving `None` as `false` keeps `place` from looping if no loop file path exists.
- `src/loop/navigate.rs:1694` uses `self.settings_stale()` in `Nav::shared`.
- `src/loop/navigate.rs:1792-1862` returns `Setup::Retry` from `Nav::place` after both `recover_notes` calls (`1804` after `source.recover_notes` and `1860` after `notes.recover_notes`) when `self.settings_stale()` is `true`.
- `src/loop/navigate.rs:2555-2690` moves `issue::working_dir_and_tools()` and `issue::locate(&here)` out of `load_nav` into `navigate`, passes `&root_path` and `blt_dir.as_deref()` into `load_nav`, and retries `place DIR` in a loop like `shared`. Dead `placing` checks after that branch are removed.
- Case groups covered:
  - D1 (lead-2): loop file lock directory deleted by notes recovery while `self.settings` is held — `shared` (`src/loop/navigate.rs:1694`), `place` source notes recovery (`src/loop/navigate.rs:1804`), and `place` target notes recovery (`src/loop/navigate.rs:1860`).
  - D2 (lead-4): current directory deleted by notes recovery before retry — `shared` and `place` both reuse `root_path` and `blt_dir` from `src/loop/navigate.rs:2665-2666`.
- `tests/cli.rs:79654-79838` adds four Linux GNU regression tests for D1 and D2. `src/loop/navigate/batch.rs` is unchanged (lead-1 and lead-3 moved to B264).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract: killed `shared DIR` with missing config dir, next `shared DIR` exits 0, writes `shared`, makes notes, leaves no journal. | `tests/cli.rs:79602` (`assert_eq!(code, Some(0))` at `79637`); passed in targeted run and both full test runs. |
| Contract and D1 (lead-2): killed `shared DIR` with missing config dir, next `place DIR` exits 0, writes `dir`, makes notes, leaves no journal. | `tests/cli.rs:79654` (`assert_eq!(code, Some(0))` at `79683`, `dir` check at `79690`); covers target recovery at `src/loop/navigate.rs:1860`. Passed in targeted run and both full test runs. |
| D1 (lead-2): `place OTHER` after killed `make` on `cfg/notes` with `XDG_CONFIG_HOME=PROJECT/cfg` exits 0, writes `dir`, removes partial source notes, leaves no journal. | `tests/cli.rs:79700` (`assert_eq!(code, Some(0))` at `79734`, `dir` check at `79741`); covers source recovery at `src/loop/navigate.rs:1804`. Passed in targeted run and both full test runs. |
| D2 (lead-4): `XDG_CONFIG_HOME=PROJECT/cfg` (missing), killed `shared PROJECT/cfg/shared` at `index.md`, retry same command with cwd `PROJECT/cfg/shared` exits 0, writes `shared`, makes notes, leaves no journal. | `tests/cli.rs:79751` (`assert_eq!(code, Some(0))` at `79779`); passed in targeted run and both full test runs. |
| D2 (lead-4) for `place`: same kill, `place PROJECT/cfg/shared` with cwd `PROJECT/cfg/shared` exits 0, writes `dir`, makes notes, leaves no journal. | `tests/cli.rs:79795` (`assert_eq!(code, Some(0))` at `79824`, `dir` check at `79830`); passed in targeted run and both full test runs. |
| New tests fail without the fix. | Ran `cargo test --locked --test cli -- loop_navigator_place_recovers_after_kill_with_empty_config_parent loop_navigator_place_recovers_source_notes_with_empty_config_parent loop_navigator_shared_recovers_when_recovery_deletes_cwd loop_navigator_place_recovers_when_recovery_deletes_cwd` before editing `src/loop/navigate.rs`: exit 101, 0 passed, 4 failed (`79683`: exit 2 `cannot write .../fresh-config/.blt-nav-loop-ae92e5ad40870251.tmp.new: No such file or directory (os error 2).`; `79734`: exit 2 `cannot write .../Proj/cfg/.blt-nav-loop-aa8a8164cf7a81c6.tmp.new: No such file or directory (os error 2).`; `79779`: exit 2 with empty stderr; `79824`: exit 2 `cannot write .../Proj/cfg/.blt-nav-loop-411e0a704bb33276.tmp.new: No such file or directory (os error 2).`). |
| Windows and macOS retry runtime. | Not verified (Linux GNU host only; Windows clippy passed). |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
- `cargo clippy --locked --quiet --all-targets --target x86_64-pc-windows-msvc -- -D warnings` passed.
- `cargo test --locked --quiet --test cli -- loop_navigator_place_recovers_after_kill_with_empty_config_parent loop_navigator_place_recovers_source_notes_with_empty_config_parent loop_navigator_shared_recovers_when_recovery_deletes_cwd loop_navigator_place_recovers_when_recovery_deletes_cwd loop_navigator_shared_recovers_after_kill_with_empty_config_parent` passed: 5 passed, 0 failed (0.22s).
- `cargo test --locked --quiet` passed: 14 passed, 91 passed, 950 passed and 1 ignored (`tests/cli.rs`), 23 passed.
- `cargo +1.89 test --locked --offline --quiet` passed: 14 passed, 91 passed, 950 passed and 1 ignored (`tests/cli.rs`), 23 passed.
- `git diff --check` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b261
Branch: b261-refresh-loop-file-lock-after-notes-recovery-deletes-fresh-config-dir
Fingerprint: HEAD 80a28fa35867602a3d688df8bf74bf607e9c5c64 diff 1470db28a7fa untracked e69de29bb2d1
