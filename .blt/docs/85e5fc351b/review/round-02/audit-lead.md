# Audit: B260, round 02 (lead)

## Verdict

no findings

## Code state

`blt-loop audit B260` printed `Code: matches the handoff (HEAD a42b8a8474520c23b0a225fbe5cbf8ca7a915a69 diff 8bcdfe5cb9e4 untracked e69de29bb2d1)`. `git status --short` in the worktree: `M tests/cli.rs` only, before and after the audit. Base: `5740ace` (`git merge-base HEAD main`).

## Findings

None.

## Verified claims

Round kind: later round. The only item to check is the rework reason from the closer (09:36:29): after the rebase on `9efda7f` (B255), `pin_loop_file()` leaves `.blt-nav-loop-*.tmp.new` next to the notes journal at a kill, and the test expected 1 journal.

- Cause, read in code: `Scope::pin` (`src/loop/navigate/batch.rs:432-445`) writes an empty `new` slot in the nearest existing ancestor of the loop file directory when that directory is missing. `Nav::shared` (`src/loop/navigate.rs:1662-1690`) calls `pin_loop_file()` before `self.commit(&batch)`, so a kill at `DIR/index.md` leaves both files. `navigate()` (`src/loop/navigate.rs:2552-2561`) runs `scope.recover_loop()` for every command; `Scope::select` walks up to the dir that holds a slot, so the old pin is found and removed by `drop_new` (`batch.rs:605-608`). Confirmed: no `src/` change needed.
- Test update (`git diff` of `tests/cli.rs`): part 1 now asserts both files after the kill and that `talk free` from the other project removes only the pin (`&journals[1..]`); part 3 (`navshared-kill-config-direct`) does a direct `shared DIR` retry with a foreign `fresh-config/README`: exit 0, file kept, notes made, `shared` set, no journals in `base3`, `fresh_cfg3`, `shared_dir3`. Read; matches the handoff.
- Conflict resolution line `remove_old_loop_temps(parent);` before `drop(pin);` in `write_loop_setting_pinned` (`src/loop/navigate.rs:1655-1656`): read; `parent` is the loop file dir, the lock is still held.
- Same case group (a kill leaves the pin `.tmp.new` with other leftovers; a later run must clean all), checked by probes (extra tests in a temp copy of the worktree, removed after):
  - `talk free` killed at the rename with `XDG_CONFIG_HOME` missing: after the kill, pin in the base dir and `.loop.json.tmp.<pid>` in `fresh-config/blt`. Next `talk ask`: exit 0, `blt/` holds only `loop.json`, no journals in base, `fresh-config`, `fresh-config/blt`.
  - `shared DIR` with DIR outside the config tree (`base/repo/shared`) and `XDG_CONFIG_HOME` missing, killed at `DIR/index.md`: pin and notes journal both in the base dir. Foreign `repo/README` added. Next `shared DIR`: exit 0, README kept, no journals.
  - `shared DIR` in the config tree, killed at `DIR/index.md`, no foreign file (the B261 case): first retry exit 2 `cannot write .../fresh-config/.blt-nav-loop-<hash>.tmp.new: No such file or directory (os error 2).`, no journals left and `fresh-config` removed; second retry exit 0. So the B261 claim in the handoff is true, the failure is one run only (no journal stays, so no lasting refusal as in this issue's Problem), and its cause (settings scope moved before the notes undo deletes the dir) is not in this branch's diff. Recorded as B261 (proposed). Not a finding on B260.
  - Part 1, part 2 and part 3 of `loop_navigator_shared_recovers_after_kill_with_nonempty_parent_dir`, and `loop_navigator_talk_removes_stale_loop_temp_after_kill`: pass in the full runs below.
- Mutants (temp copy of the worktree):
  - `remove_dir_if` (`batch.rs:2079-2090`) no longer accepts `DirectoryNotEmpty` (only that line changed): `loop_navigator_shared_recovers_after_kill_with_nonempty_parent_dir` fails at `tests/cli.rs:79644` (retry exit code). Caught.
  - `remove_old_loop_temps(parent);` removed from `write_loop_setting_pinned` (the conflict-resolved line): `loop_navigator_talk_removes_stale_loop_temp_after_kill` fails at `tests/cli.rs:79823`. Caught.
  - No other mutants: the other points (`place` call at `navigate.rs:1869-1871`, temp name filter) did not change in this round; round 01 mutants caught them.
- Contract notes: the handoff has `None`; the contract has no `Contract notes:` IDs. Nothing missing.
- Gates, run by the lead in `/config/workspace/Billet-b260`:
  - `cargo fmt --all -- --check`: exit 0
  - `cargo clippy --locked --all-targets -- -D warnings`: exit 0
  - `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0 (target installed)
  - `cargo test --locked --quiet`: exit 0 (14, 0, 91, 945 with 1 ignored, 23 passed; 0 failed)
  - `cargo +1.89 test --locked --quiet`: exit 0 (same counts)
- AGENTS.md: no comments added in code; test text only.

## Not verified

- Windows runtime behavior of `DirectoryNotEmpty` in `remove_dir_if` (only the Windows clippy gate was run). Would be confirmed by running the test suite on Windows.
