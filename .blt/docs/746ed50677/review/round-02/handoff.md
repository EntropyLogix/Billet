# Handoff: B255, round 02

## Summary

Round 01 removed the Git worktree and project checkout refusals from `blt-loop navigate shared DIR` so shared notes may live in any directory that does not overlap the project notes or the loop file, while `blt-loop` never commits shared files. Round 02 fixes D1: when the loop file directory does not exist yet, commands writing with `write_loop_setting` (`shared DIR` inside or outside the config tree, `shared --no`, and `talk`) pin the locked ancestor directory with the loop file `"new"` slot until the loop file is written, and `navigate` recovers any stale pin and re-locks the deepest directory before reading the loop file.

## Changes

- `src/loop/navigate/batch.rs`: added `LoopPin` (which removes `.blt-nav-loop-<hash>.tmp.new` on drop), `Scope::current_dir`, and `Scope::pin`.
- `src/loop/navigate.rs`: updated `navigate` to recover stale loop slots and re-acquire the loop-file lock when `scope.current_dir()` changes; added `Nav::pin_loop_file` and `Nav::write_loop_setting_pinned`, pinned `Nav::shared` before `self.commit(&batch)`, and pinned `Nav::write_loop_setting` across creating `parent` and renaming `.loop.json.tmp.<pid>` to `loop.json`. Round 01 also removed `nearest_existing_dir`, `git_not_repo`, and `git_worktree` and limited `Nav::validate_shared_path` to project notes and loop file overlap checks.
- `loop/README.md`: updated `## Navigator` to state that shared notes may live in any non-overlapping directory (also inside a Git repository or project checkout) and that `blt-loop` never commits shared files.
- `tests/cli.rs`: added `loop_navigator_loop_setting_serializes_across_fresh_config_dir` covering all D1 cases and pin recovery, added `nav_journals` checks in `loop_navigator_shared_first_setup_and_concurrent_fresh_config`, and kept the round 01 overlap and non-commit tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Remove Git worktree and project checkout refusals in `navigate shared DIR` | `src/loop/navigate.rs:1530-1554`; `tests/cli.rs:77455-77644` (`~/workspace/Navigator/shared`, `inside-shared`, `other2/a/b/c/shared`, `linked_wt/deep/missing` all exit 0 and create `index.md`) |
| Keep project notes overlap (self, child, parent, symlinks) and loop file checks | `src/loop/navigate.rs:1539-1552`; `tests/cli.rs:77154-77203`, `tests/cli.rs:77487-77507` (refuses with `shared notes overlap the loop file or project notes.`) |
| `blt-loop` never commits shared files | `tests/cli.rs:77535-77643` (with `navigator_commit` set to `on`, shared setup/edits/`say`/cross-notebook move keep `HEAD` unchanged for shared files while `topic local-only` commits only `Billet/` files) |
| Update help, role text and documentation naming removed refusals | `loop/README.md:810-824` |
| `navigate shared ~/workspace/Navigator/shared` works alongside `~/workspace/Navigator/Billet` in one Git repo | `tests/cli.rs:77471-77533` (`place ~/workspace/Navigator/Billet`, `shared ~/workspace/Navigator/shared`, `config --show` prints `Shared notes: ~/workspace/Navigator/shared`) |
| D1 cause and case group (`write_loop_setting` when loop file dir does not exist) | Cause: `Scope::loop_file` locked the nearest existing ancestor; once run 1 made a child directory before writing `loop.json`, run 2 selected the child directory, held a different lock, and overwrote run 1's entry. Case group: `shared DIR` inside config tree, `shared DIR` outside config tree, `shared --no`, `talk`, and pin recovery after a killed write. Fix: `src/loop/navigate/batch.rs:273-283`, `427-445`; `src/loop/navigate.rs:1569-1671`, `2512-2532` |
| D1 deterministic test covers each case in the case group | `tests/cli.rs:77760-77994` (`loop_navigator_loop_setting_serializes_across_fresh_config_dir`): `shared DIR` inside fresh config paused at `loop_file` (`77850-77867`) and at `index.md` (`77869-77886`), `shared DIR` outside fresh config (`77888-77905`), `shared --no` (`77907-77921`), `talk free`/`ask` (`77923-77940`), and killed `shared --no` recovered by `talk free` before serializing with `talk ask` (`77942-77993`); every case verifies `nav-blocked`, exit 0, both entries saved, and no leftover `.blt-nav-*` files |
| New deterministic test fails on round 01 code without the fix | Ran `cargo test --locked --test cli loop_navigator_loop_setting_serializes_across_fresh_config_dir -- --exact` before editing `src/loop/`: failed with exit 101, `panicked at tests/cli.rs:58686:25: navigator child output ended before [110, 97, 118, 45, 98, 108, 111, 99, 107, 101, 100, 10]: "nav-not-blocked\nnav-not-blocked\n"` |
| `loop_navigator_shared_first_setup_and_concurrent_fresh_config` passes 120 of 120 runs, 8 at a time | `tests/cli.rs:77647-77758`; built `cli` test binary via `cargo test --locked --test cli --no-run` and ran 120 invocations with 8 workers: `120 runs (8 at a time): 120 passed, 0 failed` (exit 0) |
| Two projects with no config dir and delays 0, 2, 5, 10, 20 ms lose 0 of 60 pairs per delay | Probe using `cargo build --locked --bins` in `tmp/` (`0, 2, 5, 10, 20` ms, 60 pairs each): `shared_in`, `shared_out`, `shared_no`, and `talk` all reported `lost=0/60(err=0,left=0)` at every delay (`TOTAL: lost=0, err=0, leftovers=0`, exit 0) |

## Contract notes

none

## Checks run

All checks ran in `/config/workspace/Billet-b255` with the default `TMPDIR` (and probe working files in `tmp/` were removed before fingerprint):

- `cargo fmt --all -- --check`: passed (exit 0)
- `cargo clippy -q --locked --all-targets -- -D warnings`: passed (exit 0)
- `cargo clippy -q --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: passed (exit 0)
- `cargo test -q --locked`: passed (`14 + 0 + 91 + 923 + 23 + 0 + 0 = 1051` passed, 0 failed, 1 pre-existing ignored `loop_fixture_json` at `tests/cli.rs:43342`, exit 0)
- `cargo +1.89 test -q --locked`: passed (`14 + 0 + 91 + 923 + 23 + 0 + 0 = 1051` passed, 0 failed, 1 pre-existing ignored `loop_fixture_json` at `tests/cli.rs:43342`, exit 0)
- `cargo run -q --locked -- check`: passed (`registry is clean`, exit 0)
- `cargo test --locked --test cli loop_navigator_loop_setting_serializes_across_fresh_config_dir -- --exact`: passed (`1 passed; 0 failed`, exit 0)
- 120 runs (8 workers) of `loop_navigator_shared_first_setup_and_concurrent_fresh_config --exact --quiet`: `120 passed, 0 failed` (exit 0)
- 60-pair start-delay probe (`0, 2, 5, 10, 20` ms across `shared_in`, `shared_out`, `shared_no`, `talk`): `TOTAL: lost=0, err=0, leftovers=0` (exit 0)

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b255
Branch: b255-let-shared-navigator-notes-live-in-any-directory
Fingerprint: HEAD c439b0013fec6ec1569aefbbeb07c55b604bd02f diff 4f1cac81fb98 untracked e69de29bb2d1
Change: b2dc3a1015c19449146443917467b6016ccf8956
Change base: c439b0013fec6ec1569aefbbeb07c55b604bd02f
Change tree: 195e175e04ee887cfc7e9eb0d1bef86ab654f5fc
