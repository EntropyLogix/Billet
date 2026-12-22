# Audit: B260, round 01 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B260` and `blt-loop status B260`: `Code: matches the handoff (HEAD 57f3496fd720a24dc2b3c0ef7d59d9ae9c0c0df1 diff 9633930b424c untracked e69de29bb2d1)`. Diff against base `57f3496` (merge base with `main`): `src/loop/navigate.rs` (+23), `src/loop/navigate/batch.rs` (+6 −1), `tests/cli.rs` (+194). No untracked files.

## Findings

None.

## Verified claims

- Undo keeps a non-empty directory (`src/loop/navigate/batch.rs:2047-2058`, read): `remove_dir_if` takes `DirectoryNotEmpty` like `NotFound`, the same rule as `cleanup` (`batch.rs:1969-1973`). `remove_dir_if` is used only by `rollback` (`batch.rs:1906`). Dirs are undone deepest first, so a kept dir also keeps its parents; no error, so `recover_one` (`batch.rs:1818-1830`) removes the journal.
- Old temp files removed under the loop file lock (`src/loop/navigate.rs:48-65`, `1694`, `1905-1907`, read): only `write_loop_setting` and `place` write `loop.json`; both run only with `settings` (the `Scope::loop_file` lock, `navigate.rs:2588-2603`, blocking) held. Removal runs only after the rename or `batch.commit` succeeds. No other code makes `.loop.json.tmp.<digits>` files (`grep` in `src`: `channel.rs:108` makes `.NAME.tmp.PID.COUNT`, not matched by the digits rule; `config.rs` writes `loop.json` only in its tests).
- Test 1 (`tests/cli.rs:79237`, read): kills `shared` at `fresh-config/shared/index.md`, `talk free` from `other-proj` writes `fresh-config/blt/loop.json` into the dir the run made, then `shared` again: asserts exit 0, `other`'s `talk` and `n`'s `shared` in `loop.json`, notes files present, `nav_journals` empty. Second part: DIR `repo/shared` outside the config tree, foreign `repo/README` stays byte-equal, journals empty. Both contract cases covered.
- Test 2 (`tests/cli.rs:79346`, read): kills `talk free` paused at the rename to `loop.json`, asserts one `.loop.json.tmp.<digits>` left and `loop.json` unchanged, runs `talk free` again: exit 0, `invoke` kept and `talk: free` set, no pid temp left, `.loop.json.tmp.keep`, symlink and target stay. Also covers `place`.
- Gates, run by me in `/config/workspace/Billet-b260`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14 + 0 + 91 + 944 + 23 passed, 1 ignored).
- Mutants (copy of the worktree in `tmp/`, only the two new tests run; base run: 2 passed):
  - remove-dir point: `remove_dir_if` uses `remove_dir_all` (drops the foreign file): caught, test 1 fails.
  - journal point: `recover_one` keeps the journal after `rollback`: not caught by the two new tests (the next successful commit writes and removes a journal at the same path), but caught by 18 existing tests of `--test cli -- loop_navigator` (for example `loop_navigator_writes_all_files_or_none`, `loop_navigator_recovers_stopped_bootstrap_with_missing_parents`). The point is tested.
  - temp point in `write_loop_setting`: call dropped: caught, test 2 fails.
  - temp point in `place`: call dropped: caught, test 2 fails.
  - temp point, file-type rule dropped (symlink removed): caught, test 2 fails.
  - temp point, digits rule dropped: caught, test 2 fails.
- Cases (shell probes with the worktree's debug binary and `tests/cli/loop_navigator_fault.c`, run in a temp dir outside any Git worktree because `shared` refuses dirs inside one):
  - files: checked by a probe. Before `shared --no`: `.loop.json.tmp.12345`, empty `.loop.json.tmp.0`, dir `.loop.json.tmp.777`, `.loop.json.tmp.`, `.loop.json.tmp.12a`. After: exit 0, only the first two removed. Missing loop dir: `shared --no` exit 0, makes `loop.json`. A foreign file put into DIR itself after the kill: the undo keeps DIR and the file, removes the journal; the next `shared DIR` exits 2 with `the file .../mine.txt was not made by blt-loop.`, the same as a probe of `shared` on an existing dir with a foreign file and no kill (exit 2, same message). Not a new behavior and outside the Done when cases (file in a parent dir).
  - tool failing in the middle: checked by a probe. Kill of `shared` at the rename to `loop.json` leaves `.loop.json.tmp.<pid>`; the next `talk ask` exits 0 and removes it. A failed write returns before `remove_old_loop_temps` (read).
  - parallel work: checked by a probe. 15 `talk free` from one project and 15 `talk ask` from another at the same time: all 30 exit 0, `loop.json` valid with both values, no temp left. Writers are serialized by the loop file lock (read).
  - the repository (submodules, nested checkouts, renames, long histories): not used here, because the changed code works on the config dir and the notes dir, not on the Git repository.
  - the system: Linux only. Windows: not run (see Not verified). Letter case: the temp name is made and matched by the same code with the same case. Long paths: no new path joins beyond `read_dir` entries.
  - run started again or stopped in the middle: checked by a probe. Kill at `DIR/index.md`, foreign file in the parent, kill the rerun at the same point, third run: exit 0, foreign file stays, notes complete, no journal.
- Contract notes: the issue has no `Contract notes:` IDs; handoff says `None`. Nothing missing.
- AGENTS.md: no comments in the new code (read diff).

## Not verified

- Windows: `fs::remove_dir` on a non-empty dir must give `io::ErrorKind::DirectoryNotEmpty` (Rust maps `ERROR_DIR_NOT_EMPTY` to it). The target `x86_64-pc-windows-msvc` is not installed here, so I did not run the handoff's Windows clippy. A run of the two scenarios on Windows would confirm it.
