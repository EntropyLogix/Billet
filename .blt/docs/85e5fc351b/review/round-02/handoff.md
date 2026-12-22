# Handoff: B260, round 02

## Summary

After rebase onto `5740ace` (with B255 commit `9efda7f`), `Nav::shared` calls `pin_loop_file()` before `self.commit(&batch)`. When `XDG_CONFIG_HOME` does not exist yet and `shared DIR` is killed at `DIR/index.md`, the parent directory holds both `.blt-nav-loop-<hash>.tmp.new` (from `pin_loop_file()`) and `.blt-nav-notes-<hash>.tmp.active` (from `commit()`).

A later `talk` or `shared DIR` removes `.blt-nav-loop-<hash>.tmp.new` in `navigate()` via `scope.recover_loop()` (`Self::drop_new`), and `shared DIR` removes `.blt-nav-notes-<hash>.tmp.active` via `scope.recover_notes()`. No `src/` change was needed beyond the rebased commit `a42b8a8` (which keeps `remove_old_loop_temps(parent);` before `drop(pin);` in `write_loop_setting_pinned`).

Updated `loop_navigator_shared_recovers_after_kill_with_nonempty_parent_dir` in `tests/cli.rs` to assert both files after the kill, assert `talk free` removes only the pin file, and add a third case where a direct `shared DIR` retry (with a foreign file in the new config directory and no `talk` first) cleans both files and exits 0.

## Changes

- `tests/cli.rs` (uncommitted on top of `a42b8a8`): in `loop_navigator_shared_recovers_after_kill_with_nonempty_parent_dir` (line 79595):
  - Added local helper `assert_pin_and_notes` to assert 2 sorted entries: `.blt-nav-loop-*.tmp.new` and `.blt-nav-notes-*.tmp.active`.
  - Part 1 (`navshared-kill-config`): checks both files after kill, checks `nav_journals(&[&base]) == &journals[1..]` after `talk free` from `other` (pin file removed, notes journal kept), and keeps the retry assertions.
  - Part 2 (`navshared-kill-outside`): unchanged (config dir already exists, so only `.blt-nav-notes-*.tmp.active` is left after kill).
  - Part 3 (`navshared-kill-config-direct`): kills `shared DIR` with a missing `XDG_CONFIG_HOME` at `DIR/index.md`, checks both files exist, adds `fresh-config/README` (`keep me\n`), runs `shared DIR` directly with no `talk` first, and asserts exit 0, `README` kept, notes files created, `shared` set in `loop.json`, and `nav_journals` empty.
- `src/loop/navigate.rs` (unchanged from `a42b8a8`): `remove_old_loop_temps` (line 48), called before `drop(pin);` in `write_loop_setting_pinned` (line 1655) and after `batch.commit` in `place` (line 1870).
- `src/loop/navigate/batch.rs` (unchanged from `a42b8a8`): `remove_dir_if` (line 2079) accepts `DirectoryNotEmpty` like `NotFound`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Rework reproduction before test update | `cargo test --locked --test cli -- loop_navigator_shared_recovers_after_kill_with_nonempty_parent_dir`: exit 101, panicked at `tests/cli.rs:79618:5`, `left: 2`, `right: 1` with `.blt-nav-loop-81f3170598824cdb.tmp.new` and `.blt-nav-notes-c6337ff94e77e49d.tmp.active`. |
| Later `talk` and `shared DIR` clean `.blt-nav-loop-*.tmp.new` | `src/loop/navigate.rs:2552-2561` runs `scope.recover_loop()` (`Self::drop_new` in `src/loop/navigate/batch.rs:719-726`). Verified by probes (3 cases, all cleared both files after retry) and `tests/cli.rs:79595` parts 1 and 3. |
| Undo keeps non-empty dir and removes journal (config tree with `talk` from another project, outside dir, and direct `shared DIR` retry with foreign file in config dir) | `tests/cli.rs:79595` (`loop_navigator_shared_recovers_after_kill_with_nonempty_parent_dir`): all 3 parts pass in `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`. |
| Loop file write removes old `.loop.json.tmp.<pid>` files under lock | `src/loop/navigate.rs:48`, `1655` (before `drop(pin);`), `1870`; `tests/cli.rs:79763` (`loop_navigator_talk_removes_stale_loop_temp_after_kill`): passes in both test runs. |
| All README gates pass | See Checks run (all exit 0). |
| Windows target behavior | Not verified at runtime in this round (Linux only). |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0 (14 + 0 + 91 + 945 + 23 passed, 0 failed, 1 ignored)
- `cargo +1.89 test --locked --quiet`: exit 0 (14 + 0 + 91 + 945 + 23 passed, 0 failed, 1 ignored)
- `git status --short`: `M tests/cli.rs` (no untracked files; `tmp/` is empty)

## Disputed

None.

## Unrelated problems recorded

- `B261` (proposed, noted on `B260`): introduced by `9efda7f` (B255). When `shared DIR` runs with a missing `XDG_CONFIG_HOME`, is killed at `DIR/index.md`, and no foreign file is added to that config directory, the next `shared DIR` cleans both journals but switches `self.settings` to the new config directory before `recover_notes()` deletes it, so `pin_loop_file()` exits 2 with `No such file or directory (os error 2).`.

Worktree: /config/workspace/Billet-b260
Branch: b260-let-shared-notes-setup-recover-after-a-killed-run
Fingerprint: HEAD a42b8a8474520c23b0a225fbe5cbf8ca7a915a69 diff 8bcdfe5cb9e4 untracked e69de29bb2d1
Change: b0527ca8f4adccc6ebc62c46b0a0b9e30c20bd77
Change base: 5740ace442a176068acef8c04872ab1939a4809d
Change tree: 6cc4259e5c8e2130feef83eba0baa0b9d9d2d297
