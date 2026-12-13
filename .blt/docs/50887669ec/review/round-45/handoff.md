# Handoff: B129, round 45

## Summary

Fix D1-D4 of round 44 for stage 13 (`work` and `session`). Linux checks
pass. The navigator still needs to run the macOS and Windows goldens.
Stage 13a did not start.

## Changes

- Run the three recorded shell cases with GNU or `dash` errors only on
  Linux. Keep their Rust cases on every system.
- Set `APPDATA` to the case config folder in the recipes that read the
  loop file, even when it is missing. Move the old role name call to a
  case with a fixed `loop.exe` entry on every system.
- Add release goldens for run files, a Git failure after a session
  starts, and three role refusals. For the detached start, wait for the
  worker's final `exit` file before taking the file snapshot. The
  snapshot still checks all files and the call still checks all output.
- Keep the review round count empty when the run file has no `base`
  value. An empty count does not meet the round limit.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: shell errors on macOS | `session/one-e1`, `session/start-status-e1` and `work/refusals-e1` have `linux_only: true`; their recorded expected files did not change. The `-e1-rust` cases have no OS filter. Linux replay passed. Native macOS replay is not verified in this round. |
| D2: Windows loop file | `session/one{,-e1,-e1-rust}` and `work/{profile,refusals,refusals-e1,refusals-e1-rust,run}` set `APPDATA` to `${CASE}/xdg/config`. Linux replay and Windows Clippy passed. Native Windows replay is not verified in this round. |
| D2: old role name | `session/start-renamed-role/expected.json:4-5` records exit 2 and `Next: env -u BLT_DIR <home>/loop/bin/loop.exe session start B1 design`. `session/start-status` was recorded again without that call; it still pairs `status` and `session start` on the same issue and run shapes. |
| D3: empty run | `work/empty-run/expected.json:2-28`: `status` finds no review rounds; `session start` refuses with no running supervisor run and changes no files; `work` writes a new run with `base=0`. |
| D3: foreign run | `work/foreign-run/expected.json`: `status`, `work` and `session stop` exit 0. `work` attaches; `stop` keeps the `garbage` line and writes `state=stopped`. Its `-e1-rust` pair omits only the shell arithmetic diagnostic. |
| D3: Git after start | `session/git-failure-after-start/expected.json:16-40`: the first `session start` prints `Started` and the stub worker writes `exit` with `0`. The next `hash-object` fails; the second `session start` exits 2, prints no running supervisor run and changes no files. Both calls and the file snapshots passed in shell and hand-off replay. |
| D3: role refusals | `session/start-role-gates/expected.json:2-18` checks exit 2, exact stderr and no file changes for `dev` on a review issue, `audit` on an issue claimed by `dev`, and `audit` on a closed issue. |
| D4: empty count | `src/loop/session_state.rs:522`, `src/loop/work.rs:119,312` and `src/loop/session.rs:444` keep the count optional. Before the fix, `work/foreign-run-e1-rust` failed on `review rounds: 0 of ` instead of `review rounds:  of `. It passes with the fix. |
| P5 and QC | `session/start-status` covers open optional roles, the dev limit, and review `Next:`. `session/start-status-e1-rust` still shows only the lead for B16 and lets the failed extra auditor reach launch. |

Written cases: `session/one-e1-rust`, `session/start-status-e1-rust`
and `work/refusals-e1-rust` leave out shell `mkdir`, `cat` or redirect
diagnostics. `work/foreign-run-e1-rust` leaves out the shell arithmetic
diagnostic. None can use the shell stderr for Rust under E1. Each has a
recorded partner; other output, exit codes and file changes stay the
same.

Refusals with no separate golden:

- `work`: `--profile` with no loop file or no `supervisor` key, and
  missing agent or skill, have CLI checks (`tests/cli.rs:11229`,
  `:12318`, `:12778`). More invalid config keys and profile shapes use
  the shared checks in `config` goldens.
- `session start` and `session one`: extra contract role gate shapes
  (proposed, deferred, review, closed, and unwanted claim owner) use the
  same gates as the role commands. The table covers start blocks; it
  does not repeat every role, history or retry order. The developer
  status refusal uses a review issue, not every status it rejects.
  For `one`, an existing run, an existing extra report, an extra number
  with no slot, missing agent or skill, and a loop file with no
  `supervisor` key have CLI checks (`tests/cli.rs:12852`, `:13059`,
  `:13131`). The `one` form does not repeat every `start` role check.
- `session wait`, `answer`, `stop`, and `_commit`: issue and registry
  load faults use the shared load path. `session/worker` checks a failed
  `blt show`; it does not repeat missing tools, registry or issue for
  each form. Live wait, resume and stop, and the closer commit faults
  are in `tests/cli.rs:11525`, `:13197`, `:19139`, `:19262` and `:19396`.
  The live answer and stop paths change worker files outside the call,
  so these are CLI checks, not snapshot cases.
- Common I/O faults: no separate case for each failed run state write,
  old session cleanup, report or question write, limit state write,
  answer write or detach failure, or session number exhaustion. The
  blocking run and session paths have cases; these other faults need
  more file or process fault fixtures. A failed temp folder for start,
  one or `session probe` is not verified; their common temp folder
  failure path was not changed in this round. Missing `jq`, `setsid`
  or `perl` is not a Rust refusal (E1). `_run` is an internal worker
  form; the recorded case covers agent failure, not bad internal paths
  or every missing file.

## Contract notes

QC: done. B16 in `session/start-status-e1-rust` keeps the 1.5.0 review
`Next:` line and permits the failed extra auditor to retry. No contract
change.

## Checks run

- `BLT_LOOP_GOLDEN=record BLT_LOOP_GOLDEN_RECORD_PREFIX=<case> cargo test --locked --quiet --test loop_golden loop_goldens -- --exact`:
  passed for `session/{start-status,start-renamed-role,start-role-gates,git-failure-after-start}`
  and `work/{empty-run,foreign-run}`.
- `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`,
  `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`
  and `git diff --check`: passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`:
  577 tests passed in each run, including 488 CLI and 31 golden harness
  tests. The Linux golden runner replayed the release fixtures in their
  shell and hand-off modes as set in each recipe.
- `PATH=/config/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:/usr/bin:/bin cargo test --locked --quiet --test cli`:
  488 passed; no `blt` on this `PATH`.
- No native macOS or Windows tests, commit, push, CI run or install from
  this branch.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD b7bb02dd7f0443b63d4f99bcf21b6acc6a35c7b3 diff 324443644221 untracked c95efce62c11
