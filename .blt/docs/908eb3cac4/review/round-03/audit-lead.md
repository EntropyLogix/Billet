# Audit: B261, round 03 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B261` and `blt-loop status B261`: `Code: matches the handoff (HEAD 80a28fa35867602a3d688df8bf74bf607e9c5c64 diff 8693cfb7ac9e untracked e69de29bb2d1)`. The diff is against `main` 80a28fa (branch HEAD is the same commit, all changes are not committed): `src/loop/navigate.rs` and `tests/cli.rs`. The `src/loop/navigate.rs` diff is the same code as in round 02 (retry points at 1694, 1804, 1860; `load_nav` loops at 2665-2690).

## Findings

None.

## Verified claims

- Previous decision D1 (lead-1, retry point at `src/loop/navigate.rs:1804` has a failing test): done. New test `tests/cli.rs:79751` (`loop_navigator_place_retries_after_source_recovery_restores_config_parent`) read: it kills `place old/sub` with `XDG_CONFIG_HOME=old/cfg`, then kills `rename chapter old new`, then runs `place old/sub` again and checks exit 0 (79834), `old` restored, notes made, `dir` in `loop.json` (79842), no journal. Mutant M1 below fails only this test. Done.
- Handoff Evidence rows: each names the retry point its test really proves. Checked by mutants M1-M3: the test at 79700 passes with 1804 removed and with 1860 removed, as row 3 says; 1694 is proved by 79602 and 79859; 1860 by 79654 and 79903; 1804 by 79751.
- Contract point 1 (`shared DIR` after the kill exits 0, `shared`, notes, no journal): `tests/cli.rs:79602` passes in my full run; fails in M3.
- Contract point 2 (`place DIR` after the kill exits 0, `dir`, notes, no journal): `tests/cli.rs:79654` passes in my full run; fails in M2.
- Contract point 3 (regression tests): present and they fail without their retry point (M2, M3). In round 02 all five earlier tests failed with the `main` code; code is unchanged since.
- Case group of the previous fix ("retry point in `place`/`shared` with no failing test"): all three points now have a test that fails when only that point is removed (M1, M2, M3). Root reuse (round-01 D2) is unchanged code; round-02 mutants M3/M4 for it still apply, as the tests 79859 and 79903 are unchanged.
- New test is stable: 5 runs in a row, all passed.
- Gates in the worktree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --quiet --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14, 91, 951 passed and 1 ignored, 23 passed); `git diff --check` exit 0. Windows clippy and `cargo +1.89` runs not repeated (handoff claims; code is the same as round 02).
- Mutants (copy of the worktree's tracked files and `target` in the main checkout's `tmp/`, deleted after the runs):
  - M1: lines 1804-1806 removed (`place` source recovery check). `cargo test --locked --quiet --test cli -- loop_navigator`: exit 101, 111 passed, 1 failed (`loop_navigator_place_retries_after_source_recovery_restores_config_parent`, `left: Some(2)`, `right: Some(0)` at 79834). Caught.
  - M2: lines 1860-1862 removed (`place` target recovery check). `-- loop_navigator_place`: 4 passed, 2 failed (`loop_navigator_place_recovers_after_kill_with_empty_config_parent`, `loop_navigator_place_recovers_when_recovery_deletes_cwd`). Caught.
  - M3: lines 1694-1696 removed (`shared` check). `-- loop_navigator_shared`: 5 passed, 2 failed (`loop_navigator_shared_recovers_after_kill_with_empty_config_parent`, `loop_navigator_shared_recovers_when_recovery_deletes_cwd`). Caught.

## Not verified

- Windows and macOS runtime of the retry: the tests are Linux GNU only (`LD_PRELOAD` fault library). A run on those systems would confirm it.
- Endless retry if another process keeps making a new config directory between the lock and the check: not probed; lock races are B264.
