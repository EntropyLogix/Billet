# Handoff: B261, round 03

## Summary

The retry check after source notes recovery in `place` (`src/loop/navigate.rs:1804`) is now kept and proved by a new regression test that fails when lines 1804-1806 are removed. The Evidence table now names the retry point that each test really proves. `src/loop/navigate.rs` is unchanged from round 02.

## Changes

- `tests/cli.rs:79751-79855` adds `loop_navigator_place_retries_after_source_recovery_restores_config_parent` (Linux GNU). It creates chapter `old` in `notes`, sets `use old`, kills `place old/sub` with missing `XDG_CONFIG_HOME=old/cfg` at `sub/index.md` (leaving `.blt-nav-loop-...ref` and `.blt-nav-notes-...active` in `old`), then kills `rename chapter old new` with a different `XDG_CONFIG_HOME` at `notes/current.md` (after moving `old` to `new`). The next `place old/sub` with `XDG_CONFIG_HOME=old/cfg` locks `notes/chapters` as `settings`, rolls back the rename in `source.recover_notes`, restores `old` with its `.ref` and `.active` files, and makes `self.settings` stale. Without lines 1804-1806, `notes.recover_notes` reuses stale `settings` (`notes/chapters`) at `src/loop/navigate/batch.rs:1171`, looks for `.ref` in `notes/chapters` instead of `old`, and exits 2. With lines 1804-1806, `place` retries, runs `recover_loop()` on `old`, and exits 0.
- `src/loop/navigate.rs` is unchanged from round 02. Case group D1 (lead-1, "retry point in `place` with no failing test"): all three `settings_stale()` retry points (`1694`, `1804`, `1860`) now have a test that fails when that single point is removed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract: killed `shared DIR` with missing config dir, next `shared DIR` exits 0, writes `shared`, makes notes, leaves no journal. | `tests/cli.rs:79602` (`assert_eq!(code, Some(0))` at `79637`, `shared` at `79644`). Proves retry point `src/loop/navigate.rs:1694`. Passed in full runs. |
| Contract and round-01 D1: killed `shared DIR` with missing config dir, next `place DIR` exits 0, writes `dir`, makes notes, leaves no journal. | `tests/cli.rs:79654` (`assert_eq!(code, Some(0))` at `79683`, `dir` at `79690`). Proves retry point `src/loop/navigate.rs:1860`. Passed in full runs. |
| Round-01 D1 (source recovery, empty config parent): `place OTHER` after killed `make` on `cfg/notes` with `XDG_CONFIG_HOME=PROJECT/cfg` exits 0, writes `dir`, removes partial source notes, leaves no journal. | `tests/cli.rs:79700` (`assert_eq!(code, Some(0))` at `79734`, `dir` at `79741`). Takes the retry at `1804` when unchanged, and also passes if only `1804` is removed (falls through to `1860`) or if only `1860` is removed (caught at `1804`). Passed in full runs. |
| Round-02 D1 (lead-1, `src/loop/navigate.rs:1804`): `place old/sub` after killed `place old/sub` (with `XDG_CONFIG_HOME=old/cfg`) and killed `rename chapter old new` (with another `XDG_CONFIG_HOME`) exits 0, restores `old`, writes `dir`, makes notes, leaves no journal. | `tests/cli.rs:79751` (`assert_eq!(code, Some(0))` at `79834`, `dir` at `79842`). Proves retry point `src/loop/navigate.rs:1804`. Passed in targeted run and both full runs. |
| Round-01 D2 (lead-4) for `shared`: killed `shared PROJECT/cfg/shared` with missing `XDG_CONFIG_HOME=PROJECT/cfg`, retry with cwd `PROJECT/cfg/shared` exits 0, writes `shared`, makes notes, leaves no journal. | `tests/cli.rs:79859` (`assert_eq!(code, Some(0))` at `79887`, `shared` at `79893`). Proves retry point `src/loop/navigate.rs:1694` and root reuse at `2665-2666`. Passed in full runs. |
| Round-01 D2 (lead-4) for `place`: same kill, `place PROJECT/cfg/shared` with cwd `PROJECT/cfg/shared` exits 0, writes `dir`, makes notes, leaves no journal. | `tests/cli.rs:79903` (`assert_eq!(code, Some(0))` at `79932`, `dir` at `79938`). Proves retry point `src/loop/navigate.rs:1860` and root reuse at `2665-2666`. Passed in full runs. |
| Mutant `src/loop/navigate.rs:1804-1806` removed (copy in `tmp/mutant-1804`, removed after run). | `cargo test --locked --quiet --test cli -- loop_navigator`: exit 101, 111 passed, 1 failed (`loop_navigator_place_retries_after_source_recovery_restores_config_parent`, `left: Some(2)`, `right: Some(0)`, `cannot recover .../notes/chapters/.blt-nav-loop-f67985153a9667f8.tmp.ref (journal .../notes/chapters/old/.blt-nav-notes-5cff83b1cab34a78.tmp.active): No such file or directory (os error 2).`). `tests/cli.rs:79700` still passed. Run occurred before `cargo fmt` wrapped 3 `assert_eq!` lines in the new test (line `79819` became `79834`; no logic change). |
| Mutant `src/loop/navigate.rs:1860-1862` removed (same copy in `tmp/mutant-1804`). | Targeted run of the 4 `place` tests: exit 101, 2 passed (`79700`, `79751`), 2 failed (`loop_navigator_place_recovers_after_kill_with_empty_config_parent` at `79683` and `loop_navigator_place_recovers_when_recovery_deletes_cwd` at `79917` before `cargo fmt`, both exit 2 `cannot write .../.blt-nav-loop-*.tmp.new: No such file or directory (os error 2).`). |
| Mutant `src/loop/navigate.rs:1694-1696` removed (same copy in `tmp/mutant-1804`). | Targeted run of the 2 `shared` tests: exit 101, 0 passed, 2 failed (`loop_navigator_shared_recovers_after_kill_with_empty_config_parent` at `79637` and `loop_navigator_shared_recovers_when_recovery_deletes_cwd` at `79872` before `cargo fmt`, both exit 2 `cannot write .../.blt-nav-loop-*.tmp.new: No such file or directory (os error 2).`). |
| Windows and macOS retry runtime. | Not verified (Linux GNU host only; Windows clippy passed). |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed (after running `cargo fmt --all` to wrap 3 `assert_eq!` calls in the new test).
- `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
- `cargo clippy --locked --quiet --all-targets --target x86_64-pc-windows-msvc -- -D warnings` passed.
- `cargo test --locked --quiet` passed: 14 passed, 91 passed, 951 passed and 1 ignored (`tests/cli.rs`), 23 passed.
- `cargo +1.89 test --locked --offline --quiet` passed: 14 passed, 91 passed, 951 passed and 1 ignored (`tests/cli.rs`), 23 passed.
- `git diff --check` passed.
- Mutant copy `tmp/mutant-1804` was deleted before the final fingerprint.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b261
Branch: b261-refresh-loop-file-lock-after-notes-recovery-deletes-fresh-config-dir
Fingerprint: HEAD 80a28fa35867602a3d688df8bf74bf607e9c5c64 diff 8693cfb7ac9e untracked e69de29bb2d1
Change: d22dd89ca8687a5eaf04105ee3f9a3619e077cfb
Change base: 80a28fa35867602a3d688df8bf74bf607e9c5c64
Change tree: 3cab31a2344368abfabc29ac7ec4c755e2f599f9
