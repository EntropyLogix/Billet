# Audit: B261, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B261` and `blt-loop status B261`: `Code: matches the handoff (HEAD 80a28fa35867602a3d688df8bf74bf607e9c5c64 diff 1470db28a7fa untracked e69de29bb2d1)`. The diff is against `main` 80a28fa (branch HEAD is the same commit, all changes are not committed): `src/loop/navigate.rs` and `tests/cli.rs`.

## Findings

### lead-1 (P3) The retry after source notes recovery in `place` has no test that fails without it

- Kind: normal use
- Where: `src/loop/navigate.rs:1804` (the `settings_stale()` check after `source.recover_notes`); handoff Evidence row 3 (`tests/cli.rs:79700`, "covers source recovery at `src/loop/navigate.rs:1804`").
- Problem: the handoff says `loop_navigator_place_recovers_source_notes_with_empty_config_parent` covers the check at 1804. It does not: with that check removed, the test still passes, because the later check at 1860 sees the same stale lock and makes the retry. Case group "retry point in `place` with no failing test": only the 1804 point; the 1694 and 1860 points and the D2 root reuse are caught (see mutants).
- Reproduce: in a copy of the worktree, remove lines 1804-1806 (`if self.settings_stale() { return Ok(Setup::Retry); }` after `source.recover_notes`). Run `cargo test --locked --quiet --test cli -- loop_navigator`: 111 passed, 0 failed. With a log line put at each retry point in the unchanged fix, test 79700 makes its retry at 1804; with 1804 removed it makes it at 1860 and ends the same way.
- Expected: every retry point in `place` has a test that fails when that point is removed, and the Evidence row names the point the test really covers. If no input can reach a state where only the check at 1804 helps, the handoff gives that proof, and the code has no check that no test can fail on.

## Verified claims

- Previous decision D1 (lead-2): `place DIR` takes the loop file lock again and reads `loop.json` again after notes recovery removes the lock directory. Code read: `src/loop/navigate.rs:1804` and `1860` return `Setup::Retry`; `navigate()` (`src/loop/navigate.rs:2680-2690`) calls `load_nav` again, which takes `Scope::loop_file`, runs `recover_loop` and reads `config::read_loop_file`. Test `tests/cli.rs:79654` (`assert_eq!(code, Some(0))` at 79683, `dir` at 79690, no journal at 79693) passes. Done.
- Previous decision D2 (lead-4): the retry does not use the current directory. Code read: `issue::working_dir_and_tools()` and `issue::locate` run once before both loops (`src/loop/navigate.rs:2665-2666`); `root_path` and `blt_dir` go into every `load_nav`. Tests `tests/cli.rs:79751` and `79795` pass; a log at the retry points shows `cwd_ok=false` at the retry in both tests, so the case is really reached. Other uses of the current directory after a retry: `grep current_dir()` in `src/loop/navigate.rs`, `src/loop/navigate/*.rs`, `src/loop/config.rs`, `src/loop/issue.rs` finds only `save.rs:2195` (has a fallback to the root, not on this path) and `issue.rs:266` (now called once). `config::loop_file_path` reads only environment variables. Done.
- Contract point 1 (`shared DIR` after the kill): `tests/cli.rs:79602` passes (code 0 at 79637, `shared` value at 79644, no journal at 79650).
- Contract point 2 (`place DIR` after the kill): `tests/cli.rs:79654` passes, as above.
- Contract point 3 (regression tests): the five tests fail without the fix. I put the `src/loop/navigate.rs` of `main` (80a28fa) in a copy with the new `tests/cli.rs`: 0 passed, 5 failed, each with exit 2 `cannot write .../.blt-nav-loop-<hash>.tmp.new: No such file or directory (os error 2).`
- Case group of D1 on this path ("notes recovery while the loop file lock is held, then a loop file write"): `grep` for `recover_notes`, `write_loop_setting`, `pin_loop_file` in `src/loop/navigate.rs` and `src/loop/navigate/*.rs`. Recovery with a held lock is only at 1692 (`shared`), 1802 and 1858 (`place`); all three now check `settings_stale()`. Loop file writes are only in `shared`, `place` and `talk`; `talk` runs no notes recovery. Other commands set `nav.settings = None` before their recovery (`src/loop/navigate.rs:2744-2750`). No point is missing.
- Retry loop end: after a retry, `load_nav` takes a lock whose `current_dir()` is true; the journal is gone after the first recovery, so the next recovery deletes nothing. A log at the retry points shows exactly one retry in each of the five tests.
- Changes in the move of `shared` and `place` out of the main dispatch: `shared()` sets `shown`, `dir` and `from` itself (`src/loop/navigate.rs:1685-1687`); `place` gets `nav.shown` in the loop (2684), as before at the old 2672 of `main`. `route_request` returns `Route::Project` for both words (`src/loop/navigate.rs:244-245`), so no shared route was lost. `place` with not exactly one argument still goes to the main dispatch and gets the usage, as on `main`.
- Gates: `cargo fmt --all -- --check` passed; `cargo clippy --locked --quiet --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14, 91, 950 passed and 1 ignored, 23 passed). Windows clippy and `cargo +1.89` runs not repeated (handoff claims).
- Mutants (copy in `tmp/` of the main checkout, test binary built again in the copy; the run with `main` code failing proves the copy's binary was used):
  - M1: no check at 1860 (`place` target recovery): caught by `loop_navigator_place_recovers_after_kill_with_empty_config_parent` and `loop_navigator_place_recovers_when_recovery_deletes_cwd`.
  - M2: no check at 1804 (`place` source recovery): not caught (lead-1).
  - M3: `place` loop finds the root again in each pass: caught by `loop_navigator_place_recovers_when_recovery_deletes_cwd`.
  - M4: `shared` loop finds the root again in each pass: caught by `loop_navigator_shared_recovers_when_recovery_deletes_cwd`.
  - No mutant for `settings_stale` with `None`: not a contract point; code read shows `None` gives `false`.

## Not verified

- Windows and macOS runtime of the retry: the new tests are Linux GNU only (`LD_PRELOAD` fault library). A run on those systems would confirm it.
- A state where only the check at 1804 helps (lead-1): I found none by reading `place` between 1804 and 1860 (`check_pause`, path checks, `Scope::place_notes` with a stale lock); a test or a proof from the developer would settle it.
- Endless retry if another process keeps making a new config directory between the lock and the check: not probed; lock races are B264.
