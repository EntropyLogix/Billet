# Audit: B267, round 02 (lead)

## Verdict

accepted

## Code state

`Code:` line of `blt-loop audit B267`: matches the handoff (HEAD 65db0df diff 766fde91af24 untracked e69de29bb2d1). Audited the worktree `/config/workspace/Billet-b267` as a diff against `main` (65db0df); all changes are not committed. Round 02 changed `src/loop/config.rs` (`other_shared_notes`, `normalize_shared_dir` and new helpers, unit test) and `tests/cli.rs` (three new cases in `loop_navigator_shared_not_set_header_line`).

## Findings

### lead-1 (P3) A hand-written absolute `shared` path with `..` is not collapsed, so one directory can be named two times

- Kind: normal use
- Where: `src/loop/config.rs:1366` (`normalize_shared_dir`: absolute paths skip `collapse_path`)
- Problem: a relative path of another project is now joined and collapsed, but an absolute one with `..` or `//` is kept as written. When one project has `../team` and another has the same directory written as `/x/app/../team`, the line names both.
- Reproduce: probe with the worktree binary, `HOME` and projects in a new directory `$P` under the project's `tmp/`; loop file `{"navigator":{"$P/x/app":{"shared":"../team"},"$P/y":{"shared":"$P/x/app/../team"}}}`. `blt-loop navigate` printed `other projects: $P/x/app/../team, $P/x/team`.
- Expected: the same directory is named one time. Note: `blt-loop navigate shared` writes only clean absolute paths (probe: `navigate shared ../x/./team2` wrote `$P/x/team2`), so this needs a hand-written loop file, and both names lead to the same directory.

## Verified claims

Gates, run by me in the worktree:
- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0 (14, 0, 99, 971 + 1 ignored, 23, 0, 0 passed).
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` (in a copy of the worktree): exit 0. Windows runtime not run.

Previous decision D1 (relative `shared` path of another project read from that project's root):
- Code: `src/loop/config.rs:753` passes the project key to `normalize_shared_dir`; `src/loop/config.rs:1366` joins a path that is not `~`, `~/...` or absolute to the key and collapses it (`collapse_path`, `src/loop/config.rs:1418`).
- Tests: `tests/cli.rs:79488` (`../team` under HOME gives `~/elsewhere/team`, on `start` and `load`), `tests/cli.rs:79507` (relative and absolute of one directory named one time), `tests/cli.rs:79532` (`x/y` and `.` deduplicated with absolute and `~/...`); unit test `src/loop/config.rs:2183`.
- Checked by a probe (worktree binary, new `HOME`, notes made with `blt-loop navigate make`), all on `blt-loop navigate`:
  - `../team` from `~/elsewhere/app`: `navigate shared ~/elsewhere/team`.
  - key with `/` at the end and `../team/`: same `~/elsewhere/team`.
  - `my team` (space): `'$P/x/app/my team'`, quoted.
  - `..` from `~/app`: `~`.
  - `./t` from `$P/x/a` and `../a/t` from `$P/x/b`: named one time as `$P/x/a/t`.
  - `..team/...` (dots in names, not `..`): kept as `$P/x/a/..team/...`.
  - The named DIR, run with `blt-loop navigate shared DIR`, made `$P/elsewhere/team`, the directory of the other project, and the line was gone after it (the bug of round 01 is fixed).
  - `navigate load` without saved states prints only `No saved navigator states.`; the header on `load` is checked by the test's `load-rel-*` cases (with a saved state).
- Same case group, cases of earlier rounds: `/` and `~` at the end, `~` display and deduplication still pass (`tests/cli.rs:79395` to `:79486`, full suite).

Mutants (copy of the worktree in a temporary directory; only `loop_navigator_shared_not_set_header_line` and `normalize_shared_dir_resolves_relative_paths_from_project_root` run):
- mA: join to this project's root, not the other project's key: killed by the CLI test.
- mB: join but do not collapse: killed by the CLI test and the unit test.
- mC: `..` does not remove the part before it: killed by the CLI test.
- mD: `.` not dropped: killed by the CLI test.
- Round 01 points (line place, not set/set/refused, no/one/two directories, role text, snapshots, documentation): files of those points not changed in round 02 per the handoff; the full suite, with their tests and snapshots, passes. No new mutants (later round, no new test for them).

Contract notes: the contract has no `Contract notes:` IDs; the handoff says `none`. Nothing missing.

## Not verified

- Windows runtime of the `\` to `/`, `C:/` and `//server/share` branches of `normalize_shared_dir` and `collapse_path`: only the Windows clippy build was run. A run on Windows would confirm it.
- On a file system that ignores letter case, `~/Team` and `~/team` are one directory but named two times (from round 01, not changed).
