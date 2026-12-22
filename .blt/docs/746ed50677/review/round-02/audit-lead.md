# Audit: B255, round 02 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD c439b0013fec6ec1569aefbbeb07c55b604bd02f diff 4f1cac81fb98 untracked e69de29bb2d1. I changed no file in the worktree.

D1 is fixed and each contract point is met. Both findings are also in the base code (c439b00). This change did not cause them.

## Findings

### lead-1 (P1) A killed first `shared DIR` blocks the shared notes when a directory it made is no longer empty

- Kind: forced failure
- Where: `src/loop/navigate/batch.rs`, `rollback`: the last loop, `remove_dir_if` on `plan.dirs`. Not changed by B255.
- Problem: `shared DIR` makes missing parent directories. If it is killed before its notes are complete, the next run must undo it. The undo stops with an error when one of those directories has a file from someone else. The journal stays, so each later `shared DIR` for that path refuses, from each project.
- Case group: another writer put a file in a directory that the killed run made.
  - DIR in the config tree, and another project ran `talk free` after the kill.
  - DIR in a new directory `repo/`, and a person added `repo/README` after the kill.
- Reproduce: with the test fault library, stop `navigate shared DIR` at `DIR/index.md` (`BLT_TEST_NAV_PAUSE_AT`) and kill it. Add the other file. Run `navigate shared DIR` again: exit 2, `cannot recover .../fresh/config (journal .../.blt-nav-notes-<hash>.tmp.active): Directory not empty (os error 39).` The second try and a run from the other project give the same. Both cases give the same result on the base code. The random kill probe also hit it, 1 time in 800 rounds.
- Expected: the undo keeps a directory that has files of others, removes the journal, and `shared DIR` then works. The files of others stay.

### lead-2 (P3) A killed loop file write leaves `.loop.json.tmp.<pid>`

- Kind: forced failure
- Where: `src/loop/navigate.rs:1617`, `Nav::write_loop_setting_pinned`. The base code has the same lines in `write_loop_setting`.
- Problem: when `shared`, `shared --no` or `talk` is killed before the rename, its temporary file stays next to `loop.json`. No later run removes it. The loop file stays correct.
- Reproduce: kill `navigate talk free` between the open of the temporary file and the rename, then run it again. In the random kill probe, 137 of 400 rounds left such a file.
- Expected: a later run that holds the loop file lock removes the old temporary file.

## Verified claims

- D1, cause and case group: checked by reading `Scope::select`, `Scope::pin`, `Scope::current_dir` and `navigate`, and by a probe. 60 rounds for each delay of 0, 2, 3, 5, 10 and 20 ms, no config directory, different projects. Lost entries 0, errors 0, leftover files 0 for each of these groups: `shared DIR` in config twice, outside twice, `shared --no` twice, `talk` twice, in + outside, in + `talk`, `shared --no` + in, `place` + `talk`, `talk` + `place`, in + `place`, `place` twice, and four projects at once.
- D1, killed run: checked by a probe. 2 series of 400 rounds: one run killed at a random time, two other runs, then the first again. 481 runs were killed. The only failure and lost entry is lead-1. No loop file pin stayed.
- D1, tests: `loop_navigator_shared_first_setup_and_concurrent_fresh_config` 120 of 120, 8 at a time. `loop_navigator_loop_setting_serializes_across_fresh_config_dir` 60 of 60, 8 at a time.
- `shared DIR` with no config directory does not hang: checked by the same probes (limit 20 s).
- Contract scenario: checked by a probe. Notes in `~/workspace/Navigator/Billet`, `navigate shared ~/workspace/Navigator/shared`, one Git repository: exit 0, `HEAD` did not move. A path in the project checkout: exit 0. A path inside the project notes and a path that contains them: refused.
- Files: checked by a probe. A read-only parent of the config directory: `talk`, `shared --no` and `shared DIR` refuse with `cannot write`, and nothing is made. A config directory that is a link to a missing directory: works.
- Gates, all exit 0: `cargo fmt --all -- --check`, both clippy gates, `cargo test --locked` and `cargo +1.89 test --locked` (1051 passed, 1 ignored each), `cargo package --locked` (with `--allow-dirty`), `blt check`.
- Documentation: `loop/README.md:808-824` is right. `loop/roles/navigator.md` and `src/loop/help.rs` name no removed refusal.
- Mutants, all caught:
  - no pin: `tests/cli.rs:58686`
  - pin made after the shared notes are written: `tests/cli.rs:77882`
  - no new lock after recovery: `tests/cli.rs:77965`
  - pin removed before the loop file is written: `tests/cli.rs:58686`
  - pin never removed: `tests/cli.rs:77706`
- No mutant: the points of round 01 (path checks, no commit). Their code did not change after the mutants of round 01.

## Not verified

- The lock on Windows. The Windows target passes clippy only. The new test on Windows would confirm it, but it runs only on Linux.
- The handoff claim that the new test fails on the code of round 01. I did not run that code; the "no pin" mutant fails in the same place.
