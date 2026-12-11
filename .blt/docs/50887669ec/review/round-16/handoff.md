# Handoff: B129, round 16

## Summary

Stage 3 rework only. D1 and D2 pass on Linux. The Windows build
passes Clippy. Stage 4 did not start.

## Changes

- Lock the notes directory, or the nearest existing parent while making
  it. Keep the journal and staged files with the notes. No lock file is
  left. Notes writes do not use HOME or TMPDIR for this work.
- `place` also locks its loop file directory and leaves a reference
  there until the write ends. A later call can find the journal from
  either the loop file or the notes. A blocked undo names the real path.
- The golden file check now shows all temp paths, even empty folders.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: missing and read-only TMPDIR | Recorded `navigate/unix-tmpdir-not-writable`: `topic one` uses a missing TMPDIR; `topic two` uses a folder with mode `0555`. Both exit 0 and match the output, index and topic bytes of `v1.5.0`. |
| D1: missing and read-only HOME | The unchanged `navigate/unix-home-not-writable` golden passes both calls and compares the files. `tests/cli.rs:37575` also checks a write to a chapter under a read-only notes root. |
| D1: overlap and old files | `tests/cli.rs:37156`: a call with a different TMPDIR and a `show` wait on the same notes. Both topic rows stay. `:37211`: two projects keep both loop file entries. `:37592`: a late index failure names the index and keeps the old bytes, mode and hard link inode. |
| D2: stopped write and changed environment | `tests/cli.rs:37266`: stop `topic new` at the index rename, remove TMPDIR A, set TMPDIR B and a missing HOME, then run `topic other`. The index has `api` and `other` but not `new`. No temp files stay; `topic new` can run again. |
| D2: name the failed undo and leave other notes alone | `tests/cli.rs:37306`: a failed undo names the topic file and journal. The other project can make its notes. After the mode is set back, the first project gets its old notes back. |
| D2: stopped `place` | `tests/cli.rs:37370` and `:37416`: recover from the loop file or the notes under another HOME. `:37470`: remove new parent folders after a stop, also for a Unix path with `:` and `\`, and retry. `:37523`: name a busy lock and keep the reference for the retry. |
| Stage 3: usage, replay and E3 | `cargo test --locked -q` passes all 69 golden cases on Linux. `navigate/usage` covers the navigator forms. `tests/cli.rs:36552`, `:36659` and `:36701` check no partial write, no second thread number and no topic left after an index failure. `:36495` and `tests/loop_golden.rs:1191` check for files left behind. |
| Contract checks outside this rework | The stage 4 to 14 work and the release, install and final cross-OS checks are not verified in this round. The full Linux suite also runs the earlier stage tests. The round 15 mutants were not rerun. |

## Contract notes

- No new written goldens. The Linux recorder used tag `v1.5.0` for the
  TMPDIR case. No earlier golden bytes changed.
- Calls must use the same real notes path or the same loop file to share
  a lock. Other tools need not take the lock. Overlap between distinct
  notes roots that share files, and hard power loss, are not verified.
- `place` still needs write access to the loop file it changes. The test
  for unusable HOME covers notes writes, not a write to a loop file in a
  read-only HOME.
- No macOS or Windows run. In night mode there is no push or CI run.

## Checks run

- `BLT_LOOP_GOLDEN=record cargo test --locked -q --test loop_golden loop_goldens`: pass.
- `cargo test --locked -q --test cli loop_navigator`: pass (30 tests).
- `cargo fmt --check`: pass.
- `cargo clippy --locked -q --all-targets -- -D warnings`: pass.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: pass (493 tests each).
- `cargo clippy --locked -q --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`: pass.
- `git diff --check HEAD`: pass.

## Disputed

No new dispute. Rust still checks names in memory and does not read the
notes again after a write to make the index. See round 13.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 975fc7341d53ccd5bd31b3aad537f54fc541306f diff ce53bf443587 untracked c238a003e829
