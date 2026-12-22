# Handoff: B260, round 01

## Summary

Fixed both recovery gaps after a killed navigator run.

- `rollback` keeps a directory when it is not empty (`io::ErrorKind::DirectoryNotEmpty`) and then removes the journal.
- Runs that hold the loop file lock and write `loop.json` (`write_loop_setting` and `place`) remove old regular `.loop.json.tmp.<digits>` files in the `loop.json` directory after the write succeeds.

## Changes

- `src/loop/navigate/batch.rs`: `remove_dir_if` (lines 2047-2058) treats `io::ErrorKind::DirectoryNotEmpty` like `io::ErrorKind::NotFound`, matching `cleanup`.
- `src/loop/navigate.rs`: added `remove_old_loop_temps` (lines 48-65), which removes only regular files named `.loop.json.tmp.<digits>` (not symlinks, directories, or other suffixes). Called after rename succeeds in `Nav::write_loop_setting` (line 1694) and after `batch.commit` succeeds in `Nav::place` (lines 1905-1907).
- `tests/cli.rs`: added `loop_navigator_shared_recovers_after_kill_with_nonempty_parent_dir` (line 79237) and `loop_navigator_talk_removes_stale_loop_temp_after_kill` (line 79346).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Undo keeps non-empty dir and removes journal (DIR in config tree with `talk` from another project) | `tests/cli.rs:79237` (`loop_navigator_shared_recovers_after_kill_with_nonempty_parent_dir`): kills `shared` at `fresh-config/shared/index.md`, checks `.tmp.active` journal exists, runs `talk free` from `other` with same `XDG_CONFIG_HOME` (journal stays), runs `shared` again: exit 0, `other`'s `talk: "free"` and `n`'s `shared` are both in `fresh-config/blt/loop.json`, `topics`/`open.md`/`index.md` exist, `nav_journals` is empty. Passed in `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`. |
| Undo keeps non-empty dir and removes journal (DIR in new dir outside config tree) | `tests/cli.rs:79237` (second part of `loop_navigator_shared_recovers_after_kill_with_nonempty_parent_dir`): kills `shared` at `repo/shared/index.md`, checks `.tmp.active` journal exists, writes `repo/README` (`keep me\n`), runs `shared` again: exit 0, `repo/README` stays unchanged, `topics`/`open.md`/`index.md` exist, `shared` is set in `loop.json`, `nav_journals` is empty. Passed in both test runs. |
| Loop file write removes old `.loop.json.tmp.<pid>` files after killed `talk` | `tests/cli.rs:79346` (`loop_navigator_talk_removes_stale_loop_temp_after_kill`): kills `talk free` at rename to `loop.json` via `BLT_TEST_NAV_PAUSE_AT`, checks one `.loop.json.tmp.<digits>` file stays and `loop.json` is unchanged, adds `.loop.json.tmp.keep` and symlink `.loop.json.tmp.999999`, runs `talk free` again: exit 0, `invoke: "off"` and `talk: "free"` are in `loop.json`, no regular `.loop.json.tmp.<digits>` file stays, `.loop.json.tmp.keep`, symlink, and target stay. Also writes `.loop.json.tmp.424242`, runs `place notes`, and checks `.loop.json.tmp.424242` is gone and `dir` is set to canonical `notes`. Passed in both test runs. |
| Fault proof before fix | Command: `cargo test --locked --no-fail-fast --test cli -- loop_navigator_shared_recovers_after_kill_with_nonempty_parent_dir loop_navigator_talk_removes_stale_loop_temp_after_kill`. Exit 101, 0 passed, 2 failed. `loop_navigator_shared_recovers_after_kill_with_nonempty_parent_dir` panicked at `tests/cli.rs:79273` with `left: Some(2) right: Some(0)` and `blt-loop: cannot recover .../fresh-config (journal .../.blt-nav-notes-3a9fce60db62f4ca.tmp.active): Directory not empty (os error 39).`. `loop_navigator_talk_removes_stale_loop_temp_after_kill` panicked at `tests/cli.rs:79406` with `[".../.loop.json.tmp.665597"]`. |
| Windows target behavior | Not verified at runtime (tests run on Linux only); `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0 (14 + 0 + 91 + 944 + 23 passed, 0 failed, 1 ignored)
- `cargo +1.89 test --locked --quiet`: exit 0 (14 + 0 + 91 + 944 + 23 passed, 0 failed, 1 ignored)
- `git status --short`: `M src/loop/navigate.rs`, `M src/loop/navigate/batch.rs`, `M tests/cli.rs` (no untracked files)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b260
Branch: b260-let-shared-notes-setup-recover-after-a-killed-run
Fingerprint: HEAD 57f3496fd720a24dc2b3c0ef7d59d9ae9c0c0df1 diff 9633930b424c untracked e69de29bb2d1
Change: 32e345ab632fe486aa448d4c64a54cc3b15de6ac
Change base: 57f3496fd720a24dc2b3c0ef7d59d9ae9c0c0df1
Change tree: 854e1e56947e52528330755e061b69ba2bc0272e
