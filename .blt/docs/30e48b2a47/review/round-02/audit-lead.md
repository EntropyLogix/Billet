# Audit: B292, round 02 (lead)

## Verdict

no findings

## Code state

The header `Code:` line matches the handoff: HEAD `589cc5e2ebfa3df7d626672c0f68513e21b6ec77`, diff `f65802b22e82`, untracked `e69de29bb2d1`. `git status --short` in `/config/workspace/Billet-b292` shows the seven files the handoff names; `git diff HEAD | git hash-object --stdin` gives `f65802b22e824c8c202de5062b87786755bb6689`, before and after this audit. Probes and the mutant ran in a copy in `/config/workspace/Billet/tmp/b292-lead-r2`.

## Findings

No findings.

## Verified claims

### Gates (commands run in the worktree)

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets --quiet -- -D warnings`: exit 0.
- `cargo test --quiet`: exit 0 (cli 1066 passed, 1 ignored; other suites pass).
- `grep -rn current_exe src/`: only `src/loop/main.rs:108`.

### Previous decision D1 (check before the `dev` call in `prepare_dev`)

- Read `src/loop/session.rs:1202-1275`: after `BLT_LOOP_TEST_DEV_PREPARE_GATE` it takes `start_path()` and calls `process::check_program`; on error it returns `refuse_next` (exit 2), and `deny` keeps the reason for the engine. The spawn error keeps `cannot start PATH: ERROR`.
- Read the driver (`src/loop/engine/driver.rs`): `program_changed` before prepare and after `pause_before_launch`; the prepare-failure branch takes the kept reason and calls `failed_start_stop`, which sets `retired` when the program check still fails; `retired` ends `drive_role`, the work and cruise loops and `run`.
- Callers of `prepare_dev` (`grep -n 'prepare_dev('`): `session.rs:1333` (engine), `1832`, `1846` (`session start`), `1998`, `2019` (`session one`). All go through the one check.
- Ran `loop_engine_work_does_not_call_other_version_with_dev`, `loop_engine_cruise_does_not_call_other_version_with_dev`, `loop_session_start_refuses_when_program_has_another_version` (in the full suite): pass.
- Cause of D1: a check made before a wait, and a spawn of the program after the wait. Same case group on this path, checked by probes in the copy (test functions added to the copy only):
  - `work` and `cruise`, other version put in by rename at the dev prepare gate: `failed` stop, `Reason: blt-loop at PATH is version 0.0.0; ...` before `Log: none`, answers `again` and `stop`; engine process ends; no `end` file, run state not `ended`; the logging script is never called with `dev`; `blt show` gives `status: open`, `assignee: null`, `claim_id: null` (no claim from the refused prepare). Then the same version put back by rename and `blt-loop answer B1 again --reason ...`: a new engine starts `dev` and the run ends with `Run ended: 1 issue: 1 closed`. Checked by a probe (contract point 2 on the prepare path, with the answer; the round-02 tests do not check the answer on this path).
  - `session one B1 dev` (loop file with `"invoke": "session"`), other version at the gate: exit 2, stderr starts with the same reason text, `Next:` line follows, the script is never called with `dev`. Checked by a probe (the gate auditor read this caller only).
  - Missing program and no-version program at the prepare gate (`work`, `cruise`, manual start): checked by the gate auditor's probes in round 02; the code path is the same `check_program` call; not run again.
  - Other spawns of the program: `grep -rn 'Command::new(\|run_captured(' src/loop`. Spawns of itself are only `detach` (`process.rs:532`, `start_path()`), `prepare_dev` and the closer `_commit` in `worker.rs`; each is checked right before the spawn, except `detach` for `_engine`, which needs no check (architecture decision 6). Other spawns are `git`, agents, `blt` and shells.

### Previous decision D2 (closer result lines)

- Read `src/loop/session/worker.rs:167-201`: `check_program` right before `session _commit`; on error `Not committed: REASON` and no `_commit` call.
- Read `assert_running_role_ends_after_install` and `assert_closer_does_not_commit_with_other_version` in `tests/cli.rs`: exact `Commit: ` / `Not committed: <version reason>` lines, dirty work tree, no `_commit` call. The four closer tests pass in the full suite.
- The gate auditor's mutants M2 and M3 failed these tests; their missing and no-version closer probes cover the rest of this case group. Not run again.

### Mutants

- D1 prepare-path reason (new test, cost: a stop with the wrong reason): in the copy, the prepare-failure branch at `driver.rs:2260` used `NO_START_REASON` and dropped the kept reason. `loop_engine_work_does_not_call_other_version_with_dev` and `loop_engine_cruise_does_not_call_other_version_with_dev` failed at `tests/cli.rs:88655` (the `Reason:` assertion). Caught.
- The gate auditor's M1 (check removed from `prepare_dev`), M4 (`retired` removed), M2 and M3 (closer result) cover the other round-02 changes; not repeated.
- Points without a new mutant: 1, 3, 5, 6 have unchanged tests from round 01 and probes; 7 is a grep rule; 8 is text; 9 is the gate commands.

### Contract notes

The handoff has `Contract notes: None`; the issue has no `Contract notes:` IDs. No finding.

## Not verified

- macOS and Windows runs: only Linux here. A run on each system would confirm the README and handoff text.
- The real `__skill install` directory rename (directory to a backup, new directory in): tests rename the file only. A probe with `__skill install` during a run would confirm the `missing.` or same-version path during that gap.
- `check_program` returns `Ok` for spawn errors other than `NotFound` (for example permission denied); then the start fails and the reason is `cannot start PATH: ERROR`. Read only; a probe with a program without the execute bit would confirm it.
- Probe copy `/config/workspace/Billet/tmp/b292-lead-r2` was not removed: the removal was refused by a safety check. A person can remove it.
