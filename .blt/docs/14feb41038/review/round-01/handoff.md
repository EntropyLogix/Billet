# Handoff: B264, round 01

## Summary

Navigator setup retries when recovery removes or replaces a locked directory.
The retry reads `loop.json` again and keeps settings saved by another project.

## Changes

- Bind the lock to the open directory's device and inode on Unix. On Windows,
  keep the named mutex and read the volume and file ID from a short-lived
  directory handle with all share flags.
- Retry scope selection on a missing directory or an identity change. Reject
  stale held scopes instead of trying a new nonblocking lock.
- Check scope identity during recovery and before settings writes. A retry
  drops the old state before reading or writing settings.
- Add two race tests with the Linux GNU fault helper and a portable scope test.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Directory identity and `current_dir` | `src/loop/navigate/batch.rs:272,300,474,1417` reads IDs from directory handles and checks the current directory against the held ID. `scope_rejects_a_directory_recreated_at_the_same_path` (`src/loop/navigate/batch.rs:2220`) checks the original, missing, replaced, and newly locked directory. Passed on Linux. |
| Select/open case group: vanished directory, changed selection, replaced identity | `src/loop/navigate/batch.rs:537` retries on `NotFound` or `NotADirectory`, or if the selected directory no longer matches the lock. Other lock errors take the existing error path. `loop_navigator_shared_retries_when_selected_config_dir_disappears` (`tests/cli.rs:80100`) makes six setup commands get real `ENOENT` after selection. The six and the recovery command exit 0; both projects have their settings and no navigator journals remain. |
| Stale held scope case group: notes, place, and loop references | `src/loop/navigate/batch.rs:440,480,533,800,1277` checks holds and aliases. The scope test rejects a stale borrow. `loop_navigator_place_retries_after_source_recovery_restores_config_parent` and the stopped-place recovery tests pass in the full suite. |
| Stale loop state case group: recovery during load or setup, and settings writes | `src/loop/navigate.rs:1612,1621,1689,1745,1830,2626` checks identity after recovery, around the read, and before writes. `loop_navigator_shared_reloads_settings_after_replaced_config_dir` (`tests/cli.rs:80043`) pauses recovery after deletion, then lets a second project recreate the same path with `talk: free`. Both commands exit 0, both settings are present, and no navigator journals remain. |
| Existing data | The diff leaves the lock names and order, journal names and formats, and the notes commit and rollback steps unchanged. The full suite passes, including the existing shared and place recovery tests. |
| Native macOS and Windows | Not verified. The scope test is built for both. The end-to-end fault tests use the existing Linux GNU helper. Windows MSVC cross-target Clippy passes. |

To prove the faults, I used an archive of base `f2e230af5255` in a new
`tmp/` directory, with only the test and fault helper diff applied. The
production code in that copy was unchanged.

- `cargo test --locked --quiet --test cli loop_navigator_shared_reloads_settings_after_replaced_config_dir -- --exact`
  failed: the second project's `talk` was `None`, not `Some("free")`.
- `cargo test --locked --quiet --test cli loop_navigator_shared_retries_when_selected_config_dir_disappears -- --exact`
  failed: a child exited 2 with `cannot lock navigator notes at .../fresh-config/blt: No such file or directory (os error 2)`.

## Contract notes

- 1 of 3: done. `shared`, `place`, and loop recovery retry stale holds.
  See the stale held scope evidence.
- 2 of 3: done. `talk` and `shared --no` use the same retry loop and checked
  write path. `write_loop_setting_pinned` checks after the pin and again
  before rename.
- 3 of 3: done in code. `sys::file_id` reads the Windows directory ID;
  the handle uses backup semantics and all share flags and closes at
  once. The scope test is not OS-gated; native Windows was not run.
- Continuation: the prior changes were kept and checked. Both recovery
  tests and the local gates now pass.

## Checks run

- `cargo fmt --all -- --check` — passed.
- `cargo clippy --locked --quiet --all-targets -- -D warnings` — passed.
- `cargo clippy --locked --quiet --all-targets --target x86_64-pc-windows-msvc -- -D warnings` — passed.
- `cargo test --locked --quiet` — passed; one test ignored.
- `cargo +1.89 test --locked --quiet` — passed; one test ignored.
- `git diff --check` — passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b264
Branch: b264-keep-navigator-locks-valid-when-their-directory-is-deleted-or-made-again
Fingerprint: HEAD f2e230af5255834c119248637fe3d30c8cb64d2b diff 1324ad39058f untracked e69de29bb2d1
