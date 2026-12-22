# Audit: B255, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD c439b0013fec6ec1569aefbbeb07c55b604bd02f diff 3646e6614367 untracked e69de29bb2d1. Same after the audit.

## Findings

### lead-1 (P1) Two first runs lose one loop file entry, and the test gate now fails at random

- Kind: normal use
- Where: `src/loop/navigate/batch.rs:437-491` (`Scope::open`, `Scope::select`), used by `Scope::loop_file` in `src/loop/navigate.rs` (`navigate`); write in `Nav::write_loop_setting`. Failing assertion: `tests/cli.rs:77748` in `loop_navigator_shared_first_setup_and_concurrent_fresh_config`.
- Problem: when the loop file directory does not exist, the lock is on its nearest existing parent. The first run makes the directory while it holds that lock. A second run that starts then selects the new directory, gets a different lock, reads the loop file before the first run writes it, and one entry is lost. Both runs exit 0. The race is also in the base code. There, the `git` calls that this change removes kept the first run slow enough to hide it when both start together. Now it shows in the gate, so "All README gates pass" is not true.
- Case group: every command that writes with `write_loop_setting` when the loop file directory is missing: `shared DIR` (DIR inside or outside that directory), `shared --no`, `talk`.
- Reproduce:
  - `cargo test -q --locked` in the worktree: 921 passed, 1 failed, exit 101.
  - Only that test, 120 runs, 8 at a time: branch 12 failures, base c439b00 0 failures.
  - Two projects, no config directory, `blt-loop navigate shared DIR` in both, lost entries in 60 pairs:

    | Start delay | base, DIR in config | branch, DIR in config | base, DIR outside | branch, DIR outside |
    | --- | --- | --- | --- | --- |
    | 0 ms | 0 | 41 | 0 | 33 |
    | 2 ms | 46 | 60 | 34 | 60 |
    | 5 ms | 59 | 59 | 57 | 60 |
    | 10 ms | 26 | 19 | 32 | 14 |
    | 20 ms | 0 | 0 | 0 | 0 |

  - Branch, 3 ms delay, 40 pairs: `talk free` lost 40, `shared --no` lost 39. With the config directory made before, `shared --no` lost 0. `place` lost 0.
- Expected: both entries are in the loop file after both runs exit 0, for each start delay. The full test suite passes each time.

## Verified claims

- Contract scenario: checked by a probe. Notes in `~/workspace/Navigator/Billet` and `navigate shared ~/workspace/Navigator/shared` in one Git repository: exit 0. `navigate commit` commits only `Billet/`; `shared/` stays untracked.
- Accepted paths: checked by a probe. Project checkout, relative path, linked worktree, nested repository, bare repository, ignored directory, `.git/sub`, `.blt/sh` (`blt check` stays clean).
- Overlap refused: checked by a probe. Same, inside, parent, dangling symlink, `..` parts, loop file, its parent and a path below it. `place` over, above and inside the shared notes is refused.
- No commit of shared files: checked by a probe with `navigator_commit` `on`: `topic`, `decide`, `chapter`, `remove topic`, `say`, topic moves in both directions, a chapter move, and shared files already staged. `HEAD` did not move for shared edits; commits after moves hold only `.navigator/` files.
- Documentation: `loop/README.md:808-824` is right. I searched `loop/`, `src/`, `site/`, `README.md` and `SPEC.md`: no other text names the removed refusals.
- Gates: `cargo fmt --all -- --check`, both clippy gates, `blt check` and `cargo package` exit 0. `cargo +1.89 test --locked` (README, not in the handoff) exit 0, 922 passed in `cli`. `cargo test --locked` failed (lead-1).
- Files: checked by a probe. Directory without write permission, a file as DIR, a directory with other files, a symlink loop: refused; the loop file did not change for the first two.
- A tool failing in the middle: checked by a probe. A `git` that always exits 1 does not matter, because setup no longer calls it. A stop in the middle of a write: not used here, because the change does not touch the journal.
- Parallel work: checked by a probe, see lead-1. Four runs at once in one project with the config present: correct.
- The repository: checked by a probe for nested checkouts and linked worktrees. Submodules, renames and long histories: not used here, because the path check reads no Git data now.
- The system: long path (two 200 character parts) checked by a probe. The Windows target passes clippy. Git version: not used here, because the check calls no Git.
- Run again: checked by a probe. `shared DIR` again, and after `shared --no`, exit 0 and keeps the notes.
- Mutants, all caught by the two changed tests:
  - project checkout refusal back: `tests/cli.rs:53831`, `77174`
  - Git work tree refusal back: `77501`, `77174`
  - no project notes check: `77501`, `77174`
  - no "inside" check: `53837`
  - no "contains" check: `77501`, `77174`
  - symlinks not resolved: `53837`
  - no loop file check: `77174`
  - shared edits commit: `77554`
- No mutant: help, role text and documentation (text points).

## Not verified

- A file system that ignores letter case. A probe on macOS or Windows with `shared .Navigator` when the notes are in `.navigator` would confirm it. Linux accepts it as a different directory, which is right there.
