# Audit: B261, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD 80a28fa35867602a3d688df8bf74bf607e9c5c64 diff 31fa15e5f7c4. Checked again after the audit: no change.

## Findings

### lead-1 (P1) `shared DIR` loses another project's setting when the lock directory is made again at the same path

- Kind: rare system
- Where: `src/loop/navigate.rs:1688`, `src/loop/navigate/batch.rs:427` (`Scope::current_dir`)
- Problem: the new check compares only paths. If recovery deletes the lock directory and another process makes it again at the same path before the check, the check passes. The run then keeps a lock on the deleted directory and old `loop.json` data, and overwrites the new file. The result is the same without the new check, so the defect is older than this change, but it is the stale lock this issue is about.
- Reproduce: `XDG_CONFIG_HOME=BASE/a/fresh` (missing), `DIR=BASE/a/fresh/blt/notes`. Kill `shared DIR` at `index.md`. Start `shared DIR` and pause it after `rmdir BASE/a/fresh/blt`. In another project run `talk free`: exit 0, setting saved. Resume: exit 0, but `loop.json` has only the `shared` entry; `talk` of the other project is gone.
- Expected: both settings are in `loop.json`.

### lead-2 (P2) `place DIR` has the same failure after a killed `shared DIR`

- Kind: normal use
- Where: `src/loop/navigate.rs:1796`, `src/loop/navigate.rs:1849`
- Problem: `place` also runs notes recovery while it holds the loop file lock, and does not refresh the lock. "Done when" names only `shared DIR`, so scope is the person's decision.
- Reproduce: missing `XDG_CONFIG_HOME`; kill `shared DIR` at `index.md`; add nothing; run `place DIR` with the same DIR. Exit 2: `cannot write .../fresh/.blt-nav-loop-<hash>.tmp.new: No such file or directory (os error 2).` The second `place DIR` exits 0.
- Expected: the first `place DIR` exits 0, saves `dir` and leaves no journal.

### lead-3 (P2) Parallel `shared DIR` runs can exit 2 while recovery deletes the config directory

- Kind: normal use
- Where: `src/loop/navigate/batch.rs`, `Scope::open` line 488 (`DirLock::acquire` after `select`)
- Problem: a directory chosen for the lock can be deleted by another run's recovery before it is opened. The run stops and does not choose again. The same message also came without the new check, so the defect is older than this change.
- Reproduce: kill `shared DIR` as above, then start 6 `shared DIR` runs at once from two projects. In 5 of 20 rounds one of the 6 runs had exit 2 and `cannot lock navigator notes at .../fresh: No such file or directory (os error 2).` With 2 runs at once: 0 failures in 30 rounds.
- Expected: every run exits 0.

### lead-4 (P2) Retry exits 2 with no message when the current directory was in the partial notes

- Kind: rare system
- Where: `src/loop/navigate.rs:2544` (`load_nav` called again)
- Problem: the retry reads the current directory again after recovery deleted it. The run ends with exit 2 and empty stderr. Without the change it exited 2 with a message.
- Reproduce: `XDG_CONFIG_HOME=PROJECT/cfg` (missing); kill `shared PROJECT/cfg/shared` at `index.md`; run the same command with the current directory `PROJECT/cfg/shared`. Exit 2, no output. The next run from `PROJECT` exits 0.
- Expected: exit 0 with the setting and notes saved.

## Verified claims

Gates, run in the worktree: `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, the same clippy for `x86_64-pc-windows-msvc`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --offline --quiet` and `git diff --check` all exit 0. CLI tests: 946 passed, 1 ignored, in both test runs.

Contract points:

- Retry exits 0, saves `shared`, makes the notes, leaves no journal: checked by a probe and by reading the assertions of `loop_navigator_shared_recovers_after_kill_with_empty_config_parent`.
- Regression test exists. It passed 15 of 15 repeated runs. It fails with exit 2 when the new check is off.

Mutants (in a copy, both `shared_recovers_after_kill` tests):

| Point | Mutant | Result |
| --- | --- | --- |
| exit 0 | new check off | caught |
| notes are made | return done and do not retry | caught |
| notes are made | notes batch not committed | caught |
| `shared` in `loop.json` | wrong key | caught |
| no journal | loop pin not removed | caught |

The point "a regression test covers this case" has no mutant of its own: the first row is its proof.

Case list:

- files: checked by a probe (missing config directory, extra file in a middle directory, partial notes). Unreadable loop file: not used here, because `check_loop_file_writable` returns before recovery; read, not run.
- a failure in the middle: checked by a probe (killed at `open.md`, `index.md` and `loop.json`, once and twice; the next run exits 0 with no journal).
- parallel work: checked by a probe; see lead-1 and lead-3.
- the repository: not used here, because the change does not touch git or the project root search.
- the system: checked by a probe for a config path through a symlink. Windows: clippy only. Long paths and file systems that ignore letter case: not used here, because the change adds no path building or comparison of its own.
- a run started again or stopped in the middle: checked by a probe (as above); see lead-4.

Other commands after the kill: `shared OTHER`, `shared --no`, `talk free` and `place DIR/sub` exit 0. The notes journal of the killed DIR stays until DIR is used again; the contract does not cover this.

## Not verified

- The retry on Windows and macOS. A run of the new scenario there would confirm it.
