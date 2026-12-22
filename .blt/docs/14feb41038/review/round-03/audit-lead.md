# Audit: B264, round 03 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B264` printed `Code: matches the handoff (HEAD f2e230af5255834c119248637fe3d30c8cb64d2b diff 51fb5a7b015f untracked e69de29bb2d1)`.
I read the worktree `Billet-b264` as a diff against its base `f2e230a`
(`git merge-base HEAD main`). Changed files: `src/loop/navigate.rs`,
`src/loop/navigate/batch.rs`, `tests/cli.rs`, `tests/cli/loop_navigator_fault.c`.
No new files. No debug code and no comments: `git diff f2e230a -U0` has no
added `eprintln`, `dbg!`, `println`, `fprintf`, `TODO`, `XXX`, `//` or `/*`
lines. `git status --short` in the worktree at the end shows only the same
four changed files.

## Findings

### lead-1 (P4) The `Setup::Retry` of `recover_loop` in `load_nav` repeats the check after the read

- Kind: normal use
- Where: `src/loop/navigate.rs:2611-2613` (`if matches!(scope.recover_loop()..., Setup::Retry) { continue; }`).
- Problem: every `Setup::Retry` from `recover_loop` comes from a stale
  loop-file scope (`self.current_dir()` false, or `referenced` failing with
  `stale` from `held.check_current()`, where `held` is the same scope). The
  `if scope.current_dir()` check after the `loop.json` read at
  `navigate.rs:2615` then is false too, and the loop goes again. So the
  `continue` gives the same result; only one extra read of `loop.json` is
  saved. No test fails without it. It does no harm (navigator note of round
  03: such a guard is P4, not a new round).
- Reproduce: mutant A8 in a copy of the worktree: replace the `if matches!`
  block with `let _ = scope.recover_loop().map_err(recovery_failed)?;`.
  `cargo test --locked --quiet --bin blt-loop navigate::`,
  `cargo test --locked --quiet --test cli config_dir` and
  `cargo test --locked --quiet --test cli loop_navigator_` all pass.
- Expected: no change in this round. If the code is touched again, keep one
  of the two checks (the check after the read has a test).

## Verified claims

Gates, run by me in `Billet-b264` (default `TMPDIR`):

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --quiet --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14, 106, 969 passed with 1
  ignored, and 23 passed (the counts in the handoff).
- `cargo test --locked --quiet --test cli config_dir` five times: 5 of 5
  each time (the four B264 CLI tests and the older fresh-config test).

The four new CLI tests fail on the base code: with `src/loop/navigate.rs`
and `src/loop/navigate/batch.rs` from `f2e230a` and the new `tests/cli.rs`,
`cargo test --test cli -- config_dir loop_navigator_shared_recovers` fails
`loop_navigator_shared_reloads_settings_after_replaced_config_dir`,
`loop_navigator_talk_reloads_settings_after_replaced_config_dir_before_rename`,
`loop_navigator_say_rereads_settings_when_config_dir_is_replaced_during_read`
and `loop_navigator_shared_retries_when_selected_config_dir_disappears`.

Previous decision (round 02), each item checked by a mutant (copy under
the main checkout's `tmp/`, own target dir):

- D1: M18a (stale arm in `shared`) caught by
  `navigate::tests::shared_retries_when_settings_are_stale_before_notes_lock`;
  M18b (source arm in `place`) caught by
  `place_retries_when_settings_are_stale_before_source_lock`; M18c
  (destination arm in `place`) caught by
  `place_retries_when_settings_are_stale_before_destination_lock`; M21
  (`&& lock.current_dir(&again)` removed) caught by
  `scope_open_retries_when_the_selected_directory_changes_after_acquisition`;
  M14 split: settings check caught by
  `place_notes_rejects_stale_settings_before_aliasing`, source check caught
  by `place_notes_rejects_stale_source_before_aliasing`; M5c (stale arm in
  `recover_loop`) caught by
  `recover_loop_retries_when_referenced_scope_becomes_stale`. Done.
- D2: read in the diff: no start checks in `write_loop_setting` and
  `write_loop_setting_pinned` (only the unchanged `check_loop_file_writable`);
  no second check in `place_notes`; no held check after `DirLock::acquire`
  in `open` (the held check is at the top of the loop, M15a of round 02);
  `recover_referenced` checks only `self.current_dir()`; `load_nav` has one
  check, after the read. M16b (that check made `true`) is caught by
  `loop_navigator_say_rereads_settings_when_config_dir_is_replaced_during_read`
  and `loop_navigator_loop_setting_serializes_across_fresh_config_dir`. Done.
- D3: M19 (`!metadata.is_dir()` made `false`) caught by
  `dir_lock_rejects_a_file_as_a_directory`; M20 (retry only on `NotFound`)
  caught by `scope_open_retries_after_the_selected_directory_becomes_a_file`
  and `recover_loop_retries_when_referenced_scope_becomes_stale`. Done.

Mutants for the contract points (full round):

| Contract point | Mutant | Result |
| --- | --- | --- |
| 1 Identity of the directory object | A1: Unix `DirLock::current_dir` compares only `is_dir()` | caught by 6+ unit tests and the talk and say CLI tests |
| 2 `current_dir` false when missing or replaced | A3: `&& self.lock.current_dir(&dir)` removed in `Scope::current_dir` | caught, same tests as A1 |
| 3 `open` retries a missing directory | A4: retry only on `NotADirectory` | caught by `loop_navigator_shared_retries_when_selected_config_dir_disappears` (`tests/cli.rs:80249`) |
| 3 Non-transient errors keep their behavior | A5: every acquire error retried | caught: `loop_navigator_refuses_a_busy_interrupted_place` does not end (busy lock retried for ever); I stopped it |
| 4 Borrowed scope validated | A6: `held.check_current()?` removed at the top of `open` | caught by `scope_rejects_a_directory_recreated_at_the_same_path` and `replay_leaves_a_journal_when_referenced_settings_scope_is_stale` |
| 5 Reread before write | A7: `settings_stale()` before the rename made `false` | caught by `loop_navigator_talk_reloads_settings_after_replaced_config_dir_before_rename` (`tests/cli.rs:80131`) |
| 5 Same | A9: `settings_stale() \|\| !scope.current_dir()` after recovery in `shared` made `false` | caught by `loop_navigator_shared_recovers_after_kill_with_empty_config_parent` and `loop_navigator_shared_recovers_when_recovery_deletes_cwd` |
| 5 Same | A8: `Setup::Retry` of `recover_loop` ignored in `load_nav` | not caught; equal to the check after the read (lead-1, P4) |
| 6 Compatibility | none | read: no change to slot names, `states()`, journal or reference formats, or lock order. `recover_loop` now returns after the `ref` state; `ref` is the last state of `Kind::LoopFile`, so the order is the same |

Note on acceptance regression 1: with A1 alone,
`loop_navigator_shared_reloads_settings_after_replaced_config_dir` still
passes. I added prints in a copy: with the real code the retry run sees
`settings_stale=true` on `fresh-config/blt` after recovery (identity); with
A1 the notes-scope check `!scope.current_dir()` (path changed) gives the
retry. The test reproduces the case of the criterion and fails on the base
code; the identity rule itself is caught by the other tests above. No
finding.

Navigator notes of round 01: note 1 (stale held scope gives `Setup::Retry`,
not a new non-blocking lock): read, the three arms are in place and tested
(M18a-c). Note 2 (`talk` and `shared --no`): `talk` runs in the same retry
loop as `shared` (`navigate.rs:2702-2716`); both return `Setup::Retry` from
the check before the rename (A7 caught). Note 3 (Windows): `sys::directory_id`
opens with `FILE_FLAG_BACKUP_SEMANTICS`, access 0 and all three share
flags, and drops the handle at once (`batch.rs:1413-1423`); read, Windows
build and Clippy clean.

Cases past the handoff (full round), with the worktree binary in a new
directory under the main checkout's `tmp/`:

- Files missing: checked by a probe and tests: the four CLI tests delete
  the config directory; all pass.
- Files unreadable: checked by a probe: `navigate shared DIR` with `DIR`
  mode 300 exits 2 with `cannot lock navigator notes at ...: Permission
  denied (os error 13).` at once (no retry loop). `navigate talk free` with
  the config `blt` directory mode 300 exits 2 with `cannot write
  ~/.config/blt/loop.json` (the existing `PermissionDenied` fallback).
- Files not made by the tool, empty: checked by a probe: empty `loop.json`
  and `{bad` both exit 2 with `the loop file ... is not valid`, file not
  changed; `~/.config/blt` as a regular file exits 2 with `cannot write
  ~/.config/blt`.
- A tool failing in the middle (all or nothing): checked by tests:
  `interrupt_shared_setup` kills the first run at `index.md`; the next run
  recovers, exits 0, no journals.
- Parallel work: checked by a probe: 20 parallel `talk` runs from four
  projects, then 4 parallel `shared` runs: all exit 0, `loop.json` has
  `talk` and `shared` for all four projects, no `.blt-nav-*` files left.
  Also the six-run CLI test, five times.
- Other issues changing main: not used here: `main` moved (release 1.5.6)
  but the rebase is at integration, as in round 02.
- The repository (submodules, nested checkouts, renames, long histories):
  not used here, because the change touches only lock directories of notes
  and of `loop.json`, not git data.
- The system, long paths: checked by a probe: `navigate shared` with a
  1854-byte path, then `talk ask`: both exit 0.
- The system, another OS, another git version, letter case: not used here,
  because no macOS or Windows machine and no case-insensitive file system is
  on this machine; see "Not verified".
- A run started again or stopped in the middle: checked by tests: the kill
  at `index.md` and the resumed run in the two shared CLI tests.

Contract notes: the header listed no `Contract notes:` IDs; the handoff
says the same.

## Not verified

- Native macOS and Windows runs of round 03 (contract: tests pass on Linux,
  macOS and Windows). Round 01 passed natively (navigator note); round 03
  builds for `x86_64-pc-windows-msvc` with Clippy clean, and the new unit
  tests are not OS-gated. The four CLI tests are Linux GNU only (fault
  helper). A run on `billet-mac` and `billet-win` would confirm.
- On Windows, a directory in delete-pending state may give
  `PermissionDenied`, not `NotFound`, in `directory_id`, so `open` would not
  retry (noted in round 01). A Windows test that removes the directory
  while another handle is open would confirm.
- The rebase on the new `main` (1.5.6) may conflict in
  `src/loop/navigate.rs` and `tests/cli.rs`; not checked.
