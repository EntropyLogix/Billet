# Handoff: B129, round 13

## Summary

Stage 3 (navigator) is ported. The stage 3 goldens were recorded from
`v1.5.0` first; then `navigate` was handed off to Rust. All goldens pass
against the shell and the hand-off. All CLI tests pass with the hand-off
on. README gates, `cargo +1.89 test --locked` and the Windows Clippy check
pass. CI run 48595358884 started on `b129-ci`; its result is not checked
here.

## Changes

- `src/loop/navigate.rs` (new): `navigate` and all its subcommands. Each
  command reads every file once, makes all new texts in memory, then
  writes them in one step (`Batch::commit`, line 575): first all temp
  files, then the moves, then the renames; on a failure it puts back the
  old bytes and removes new folders. No `*.bak.*`, `move.log.*` or
  `*.append.*` files. A thread number that does not fit refuses
  (`next_thread`, line 1416).
- `src/loop/config.rs` (new): reads `.blt/config.json` (mode check) and
  the loop file, with the full loop file checks of 1.5.0. The navigator
  needs them now; stage 4 will use them too.
- `src/loop/json.rs` (new): JSON values that keep key order and number
  text, as `jq` 1.7 prints them.
- `src/loop/main.rs`: `navigate` runs `navigate::run`.
- `loop/bin/loop:11286`: `navigate` is no longer in the shell-only list.
- `src/loop/jq_text.rs:71`: `tostring` gave wrong text for an object with
  spaces after `{` (pretty JSON). Found by the `place` golden. Unit test:
  `src/loop/jq_text.rs:205`.
- `src/loop/issue.rs:212`: `locate` in a linked worktree at its top gave
  the main path with an end `/`. Found by `tests/cli.rs:35524`
  (`loop_navigator_finds_the_notes_directory`).
- Golden harness: new steps `chmod` and `symlink` (Unix only,
  `tests/loop_golden.rs:173`, `:187`); normalizer kind `day` (replaces
  only the dates of the call's day; refuses if none), unit test
  `tests/loop_golden.rs:1243`; the sandbox opens locked folders before it
  reads or removes them (`tests/loop_golden/sandbox.rs`).
- `tests/loop_golden.rs:962`: the hand-off dispatch test now expects
  `navigate` to be handed off and uses `invoke` as the command that is
  not.
- `tests/golden/loop/navigate/**`: 18 cases, 281 calls (14 recorded, 4
  written). Every recipe sets `APPDATA` to the loop file folder, so
  Windows uses the same loop file (E5).
- `tests/cli.rs`: shim tests changed under G7 (see Contract notes).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: goldens recorded before the port | `BLT_LOOP_GOLDEN=record cargo test --locked -q --test loop_golden loop_goldens` recorded the 14 recorded cases from `git archive v1.5.0 loop` before `navigate.rs` existed. A second record after the port gave no change in `git status`. |
| D1: every subcommand of 1.5.0 usage | `usage` (19 calls: no args, unknown, each subcommand with too few and too many words); `start`, `make`, `place`, `topics`, `decide-open`, `done`, `chapters`, `move`, `foreign`, `settings`, `loop-file-problems`, `unix-blt-dir`, `unix-symlinks`: success path and each refusal kind (no registry, bad config, bad loop file, missing notes, foreign files, bad names, missing topic or thread, moved threads, Git `Not committed:` list). |
| D1: hand-off on | `loop/bin/loop:11286`. `tests/loop_golden.rs:962` passes. |
| E3: all or nothing (decide, open, done, topic, chapter, use, move, place) | Written `navigate/unix-all-or-nothing` call 0: `decide` with a read-only notes folder refuses and changes nothing (1.5.0 changes `topics/api.md`; checked by a probe of 1.5.0 in `tmp/`). Call 1: `place` with a read-only loop file folder makes no notes (1.5.0 makes them; probe). Written `navigate/unix-permissions` calls 5-17. `tests/cli.rs:36530` (`loop_navigator_writes_all_files_or_none`): 7 commands with locked folders; files the same byte for byte, no left files. |
| E3: no second `T1` | Written `navigate/thread-count`: after `T9223372036854775807`, `open` and `move` refuse with `blt-loop: cannot read <path>/open.md; the notes did not change.` and change nothing. 1.5.0 wraps to `T-9223372036854775808` (probe). `tests/cli.rs:36637`. |
| E3: `move` and `topic` leave no temp or backup files | `navigate/unix-permissions` compares all files after each `move` and `topic` refusal (calls 5, 10-12, 14-15, 17). `tests/cli.rs:36473` locks 4 folders in turn, then checks no `*.tmp.*`, `*.bak.*`, `*.append.*`, `move.log.*`. |
| E3: real error of a failed name check | Not possible in Rust; see Disputed. |
| `topic` index-write case | `navigate/unix-permissions` call 5: read-only notes folder, writable `topics/`: exit 2, `blt-loop: cannot write <case>/work/.navigator/index.md`, no file changed (no `topics/new.md`). Same result as 1.5.0. `tests/cli.rs:36679`. |
| E4 / B147 | Written `navigate/unix-cwd-line-break`: the working folder `work/project\n` has its own registry; `make` and `topic` use it. 1.5.0 drops the line break and uses `work/project`. |
| E1 | `navigate/unix-permissions` is the 1.5.0 recording with 15 lines removed: the `mktemp`, `mv`, `sed`, `awk` error lines and one `loop: 10284: cd: can't cd` line. Exit codes, stdout, `blt-loop:` lines and files are as recorded. |
| CI | Run [48595358884](https://github.com/EntropyLogix/Billet/actions/runs/48595358884), commit `f6852d3036adc10d193c028ee99cd7c8981ef307` (`gh run list` gave this SHA), tree `e72f3c897c3ab436e8b2c3bc47f4c47abb8ea9b3` from the worktree in a separate index, parent `ae20c67`. The CI branch moved by fast-forward; the issue branch and its index stayed the same. CI results are not verified here. |

## Contract notes

- Written cases and reasons:
  - `navigate/unix-permissions`: 1.5.0 prints tool error lines (E1).
  - `navigate/unix-all-or-nothing`: 1.5.0 writes part of the files (E3).
  - `navigate/thread-count`: 1.5.0 makes a negative thread number (E3).
  - `navigate/unix-cwd-line-break`: 1.5.0 loses the end line break (E4).
  The earlier written cases are unchanged.
- G7 in `tests/cli.rs`:
  - `loop_navigator_move_keeps_the_notes_when_a_write_fails`: `mv` shim
    replaced by read-only folders.
  - `loop_navigator_refuses_when_the_thread_numbers_cannot_be_read`
    (`sed` shim) replaced by
    `loop_navigator_refuses_when_the_thread_count_fails` (a thread number
    that does not fit).
  - `loop_navigator_topic_removes_the_new_file_when_the_index_cannot_be_made`:
    `awk` shim replaced by a read-only notes folder.
  - `loop_navigator_index_refuses_when_a_file_cannot_be_read`: the
    `chmod 000` part stays; the `awk` and `grep` shim part goes. Rust
    reads each file once, before any write, so no later read can fail.
  - `loop_navigator_move_refuses_when_an_index_cannot_be_made` (`awk`
    shim) goes: same reason; the unreadable file case is call 13 of
    `navigate/unix-permissions` and the test above.
  - `loop_navigator_index_checks_each_read` (`grep`, `awk` shims) goes:
    same reason; counts come from the one read in memory.
  - `loop_navigator_move_keeps_the_backups_when_the_undo_fails` (`mv`
    shim) goes: Rust makes no backups (E3), and no fault without a shim
    makes the undo fail after the renames passed.
  - The `readlink` shim in `loop_renamed_command_next_quotes_script_and_args`
    stays: it runs the 1.5.0 shell side of the old name.
  - New: `loop_navigator_writes_all_files_or_none` (`tests/cli.rs:36530`).

## Checks run

- `cargo fmt --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked`: pass (13 + 23 + 428 + 18 tests).
- `cargo +1.89 test --locked`: pass (same counts).
- `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`: pass.
- Record again from `v1.5.0`: no change.

## Disputed

- E3 "a failed check of a name reports the real error" and "`decide`,
  `open` and `done` when the read after the write fails": in Rust the
  name check is a byte check in the process, and there is no read after
  the write (the index comes from the texts in memory). Neither can
  fail, so there is no case. All-or-nothing writes of these commands
  are covered (rows above).

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 975fc7341d53ccd5bd31b3aad537f54fc541306f diff 8085c8e803c4 untracked 12a8659266d2
