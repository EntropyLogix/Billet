# Handoff: B264, round 03

## Summary

Round 03 finishes the fixes after round 02. It keeps the identity checks and
retry boundaries that the contract needs, removes the duplicate stale checks
from D2, and adds one test for each guard that stays in D1 and D3. No new
guards and no contract change.

## Changes

- `Scope::open` binds a lock to the directory identity and retries
  `NotFound` or `NotADirectory` during acquisition. It checks the selected
  path and the locked identity after the lock (`src/loop/navigate/batch.rs:532-575`).
- `Scope::current_dir` checks the path selection and the held directory
  identity. `DirLock` stores device and inode on Unix and the existing Windows
  file ID from a short-lived directory handle (`batch.rs:255-315,472-476`).
- `place_notes` checks `settings` and `source` before an alias
  (`batch.rs:439-449`). The second check after the scope is made is absent.
- `recover_loop` returns `Setup::Retry` for a stale held scope or a stale
  referenced scope (`batch.rs:796-824`). `recover_referenced` keeps only its
  own scope check (`batch.rs:826-829`). `replay` keeps its two stale guards
  (`batch.rs:1276-1301`).
- `write_loop_setting` and `write_loop_setting_pinned` have no start stale
  checks; the existing writable check stays. The single stale check before
  the rename stays (`src/loop/navigate.rs:1660-1664`). `shared` and `place`
  return `Setup::Retry` for a stale acquisition
  (`navigate.rs:1703-1707,1825-1829,1884-1889`). They keep the stale checks
  after recovery (`navigate.rs:1711,1833,1893`).
- `load_nav` keeps one `scope.current_dir()` check after the `loop.json`
  read (`navigate.rs:2614-2617`). The pre-read check is gone.
- D3 keeps the `NotADirectory` guard in `DirLock::acquire` and the retry in
  `Scope::open` (`batch.rs:284-286,557-561,1418-1421`).
- Added tests: three unit tests for the stale arms in `navigate.rs`, six
  unit tests for the guards in `batch.rs`, and one CLI test for the `load_nav`
  read check in `tests/cli.rs`. No comments or debug output were added.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 shared stale arm | `navigate::tests::shared_retries_when_settings_are_stale_before_notes_lock` (`src/loop/navigate.rs:2990`) passes. With `Err(error) if error.stale` at `navigate.rs:1705` removed, `cargo test --locked --quiet --bin blt-loop navigate::tests::shared_retries_when_settings_are_stale_before_notes_lock -- --exact` fails: the command prints `cannot lock navigator notes ... the locked directory was replaced.` and the assertion fails, exit 101. |
| D1 place source stale arm | `navigate::tests::place_retries_when_settings_are_stale_before_source_lock` (`navigate.rs:3009`) passes. With the arm at `navigate.rs:1827` removed, the same command with this test fails at the `Ok(Setup::Retry)` assertion, exit 101. |
| D1 place destination stale arm | `navigate::tests::place_retries_when_settings_are_stale_before_destination_lock` (`navigate.rs:3025`) passes. With the arm at `navigate.rs:1887` removed, the same command with this test fails at the `Ok(Setup::Retry)` assertion, exit 101. |
| D1 identity after acquisition | `navigate::batch::tests::scope_open_retries_when_the_selected_directory_changes_after_acquisition` (`batch.rs:2295`) passes. With `&& lock.current_dir(&again)` at `batch.rs:565` removed, the test fails with `assertion failed: scope.current_dir()`, exit 101. |
| D1 start checks of `place_notes` | `place_notes_rejects_stale_settings_before_aliasing` (`batch.rs:2314`) and `place_notes_rejects_stale_source_before_aliasing` (`batch.rs:2332`) pass. Removing `settings.check_current()?` at `batch.rs:446` fails the settings test; removing the source check at `batch.rs:447-449` fails the source test; both exit 101. |
| D1 `recover_loop` stale arm | `recover_loop_retries_when_referenced_scope_becomes_stale` (`batch.rs:2409`) passes. With `Err(failure) if failure.stale => return Ok(Setup::Retry)` at `batch.rs:811` removed, the test fails at `matches!(scope.recover_loop(), Ok(Setup::Retry))`, exit 101. |
| D2 duplicate stale checks | Read in the code: no `settings_stale` check at the start of `write_loop_setting` (`navigate.rs:1612-1616`) or `write_loop_setting_pinned` (`navigate.rs:1618-1619`); no second check in `place_notes` after the scope is made (`batch.rs:439-466`); no held check after `DirLock::acquire` in `open` (`batch.rs:549-565`); no `notes.current_dir()` check in `recover_referenced` (`batch.rs:826-829`); no `scope.current_dir()` check before the `loop.json` read in `load_nav` (`navigate.rs:2608-2617`). The existing `check_loop_file_writable` calls are unchanged from `main`. |
| D2 `load_nav` read check | `loop_navigator_say_rereads_settings_when_config_dir_is_replaced_during_read` (`tests/cli.rs:80151`) passes. Removing the `if scope.current_dir()` check at `navigate.rs:2615` makes the test fail with exit 2 and `blt-loop: talk is set to ask.` where exit 0 is expected, exit 101. |
| D3 file replaces selected directory | `dir_lock_rejects_a_file_as_a_directory` (`batch.rs:2385`) and `scope_open_retries_after_the_selected_directory_becomes_a_file` (`batch.rs:2374`) pass. Removing the Unix `is_dir()` check at `batch.rs:284-286` fails the lock test; removing the `NotADirectory` retry at `batch.rs:557-561` fails the scope test with `scope could not be opened`; both exit 101. |
| Contract 1 and 2: identity and `current_dir` | `scope_rejects_a_directory_recreated_at_the_same_path` (`batch.rs:2270`) asserts true while current, false when missing, false when recreated at the same path, a stale borrow is rejected, and a fresh lock is current. The Windows code uses the existing `sys::file_id` through `sys::directory_id` (`batch.rs:1413-1421`). |
| Contract 3: open retry and no exit-2 lock error | `loop_navigator_shared_retries_when_selected_config_dir_disappears` (`tests/cli.rs:80194`) passes in the full suite. It starts concurrent shared setup runs during recovery, deletes the selected config directory, and asserts every run exits 0, no `No such file or directory` error, both settings, the shared index, and no journals. |
| Contract 4: borrowed scope validation | The two `place_notes_rejects_stale_*` tests (`batch.rs:2314,2332`) and `scope_rejects_a_directory_recreated_at_the_same_path` (`batch.rs:2270`) cover stale settings, stale source, and stale held borrow. |
| Contract 5: retry and reread after recovery | `loop_navigator_shared_reloads_settings_after_replaced_config_dir` (`tests/cli.rs:80043`) and `loop_navigator_talk_reloads_settings_after_replaced_config_dir_before_rename` (`tests/cli.rs:80100`) pass. Both assert exit 0, both projects' settings in `loop.json`, and no journals. `recover_loop_retries_when_its_directory_is_replaced` (`batch.rs:2395`) and `recover_referenced_retries_when_its_directory_is_replaced` (`batch.rs:2425`) pass. |
| Contract 6: compatibility | The diff changes no lock slot names, journal formats, lock order, or notes transaction steps. The full test suite passes, including the existing shared and place recovery tests. |

## Contract notes

No `Contract notes:` IDs were listed in the role header.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
- `cargo clippy --locked --quiet --all-targets --target x86_64-pc-windows-msvc -- -D warnings` passed.
- `cargo test --locked --quiet` passed: 14, 106, 969 passed with 1 ignored, and 23 passed.
- `cargo +1.89 test --locked --quiet` passed with the same counts.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b264
Branch: b264-keep-navigator-locks-valid-when-their-directory-is-deleted-or-made-again
Fingerprint: HEAD f2e230af5255834c119248637fe3d30c8cb64d2b diff 51fb5a7b015f untracked e69de29bb2d1
Change: b1ca2bdc8a81eba21a5e3ade263d8227ca889c9a
Change base: f2e230af5255834c119248637fe3d30c8cb64d2b
Change tree: c014aabb02a301439e26dc483115a8f175fc55c7
