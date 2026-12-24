# Audit: B292, round 02 (gate)

## Verdict

no findings

## Code state

The header `Code:` line matches the handoff: HEAD `589cc5e2ebfa3df7d626672c0f68513e21b6ec77`, diff hash `f65802b22e82`, untracked `e69de29bb2d1`. `git status --short` in `/config/workspace/Billet-b292` shows the same seven modified files the handoff names: `README.md`, `src/loop/engine/driver.rs`, `src/loop/main.rs`, `src/loop/session.rs`, `src/loop/session/process.rs`, `src/loop/session/worker.rs`, `tests/cli.rs`. `git diff HEAD | git hash-object --stdin` gives `f65802b22e824c8c202de5062b87786755bb6689`. The branch HEAD is the merge base with `main`; `main` has two later navigator commits that are not in this worktree. Probes and mutant copies ran in `/config/workspace/Billet/tmp/b292-audit-r2` and `/config/workspace/Billet/tmp/b292-mut-bak` and were removed after.

## Findings

No findings.

## Verified claims

### Gates and handoff checks

- `cargo fmt --check`: passed (exit 0).
- `cargo clippy --all-targets --quiet -- -D warnings`: passed (exit 0).
- `cargo test --quiet`: passed (exit 0; CLI 1066 passed, 1 ignored; `loop_prompts` 23 passed).
- `grep -rn current_exe src/`: finds only `src/loop/main.rs:108`.
- Read the `README.md` paragraph and the handoff rows for README and macOS/Windows. The README says: same version goes on; another version, missing program or no version gives a `failed` stop with a `Reason:` line and the engine ends while the run does not end; `answer ID again`, `work ID` or a navigator command starts a new engine; roles that already run end and the new engine takes their results; macOS behaves as Linux; on Windows the install fails while an engine runs. The round-02 handoff says this is unchanged from round 01; the round-01 handoff gives the reasons (`current_exe()` gives the path on macOS; a running `.exe` cannot be replaced on Windows).
- Read the diff against HEAD. The new code has no comments. The changed code for `prepare_dev`, `failed_start_stop`, `retired` and the closer worker is as the handoff describes.

### Previous decision D1

- Read `src/loop/session.rs:1202-1275` (`prepare_dev`): after the `BLT_LOOP_TEST_DEV_PREPARE_GATE` wait and before the `dev` spawn it gets `start_path()` and calls `process::check_program`. On failure it returns `refuse_next` with the reason text; `deny` stores that text through `note_start_reason`. The prepare lock drops on the return. Read `src/loop/session.rs:1614-1622` (`session_launch`), `1819-1833` (`session_start`) and `1990-2000` (`session_one`): each caller also checks the program. Read `src/loop/engine/driver.rs:1748-1792`: `failed_start_stop` writes `Reason:` before `Log: none` and now sets `retired` when `check_program` fails after the stop; the prepare-failure branch at `2255-2267` uses `take_start_reason` and calls it.
- Ran the tests `loop_engine_work_does_not_call_other_version_with_dev`, `loop_engine_cruise_does_not_call_other_version_with_dev` and `loop_session_start_refuses_when_program_has_another_version`: all pass. They check exit code 2 and the reason line for the manual start, and that the logging script is never called with `dev`.
- Mutant M1: removed the `check_program` block from `prepare_dev` in the copy. The three tests failed with `dev B1` in the program-call log (`--version` calls also logged). This is the round-01 failure the handoff claims.
- Mutant M4: removed the `retired` set in `failed_start_stop` in the copy. `loop_engine_work_does_not_call_other_version_with_dev` failed after the engine stayed alive (timeout at `tests/cli.rs:14219`, "engine ended"). This confirms the round-02 `retired` fix.
- Probes in the copy on the `prepare_dev` path:
  - Missing program at the dev prepare gate for `work` and `cruise`: failed stop with `Reason: blt-loop at PATH is missing.` before `Log: none`, engine ends, no end file, no `cruise-calls`.
  - No-version script at the gate for `work` and `cruise`: failed stop with `Reason: blt-loop at PATH gives no version.` before `Log: none`, engine ends, no end file, script never called with `dev`.
  - Same version replaced by rename at the gate for `work` and `cruise`: next role starts, no `failed` stop, run ends with 1 issue closed.
  - Manual `session start` for dev with missing program at the gate and with no-version script at the gate: both exit 2, stderr starts with `blt-loop: blt-loop at PATH is missing.` or `... gives no version.`, and the no-version script is never called with `dev`.

### Previous decision D2

- Read `tests/cli.rs:88424-88476` (`assert_running_role_ends_after_install`): the same-version closer branch requires a `result` that starts with `Commit: `, no `result` that starts with `Not committed: ` and none that contains `version`. Read `tests/cli.rs:88478-88560` (`assert_closer_does_not_commit_with_other_version`): it requires a `result` that starts with `Not committed: blt-loop at PATH is version 0.0.0; this engine is version X. Start the run again to use version 0.0.0.`, no `Commit: ` result, no `_commit` in the program-call log and a dirty `git status`. Read `src/loop/session/worker.rs:170-199`: the closer worker uses `start_path()`, calls `check_program`, and on an error writes `Not committed: REASON` without calling `_commit`.
- Ran both same-version closer tests and both other-version closer tests: all pass. Read the changed `loop_work_engine_saves_a_real_failed_launch_after_info`: it requires `Reason: cannot start ...` before `Log: none`; it passes.
- Mutant M2: after a good `_commit`, changed the same-version result line to `Not committed: fixed 0` in the copy. `loop_engine_work_closer_commits_after_install` and `loop_engine_cruise_closer_commits_after_install` failed with `["Not committed: fixed 0\n"]`.
- Mutant M3: changed `Not committed: {reason}` to `Commit: {reason}` in the other-version branch of `worker.rs` in the copy. Both `loop_engine_work_closer_does_not_commit_with_other_version_after_install` and `loop_engine_cruise_closer_does_not_commit_with_other_version_after_install` failed because no `Not committed:` result appeared.
- Probes in the copy with a closer running during the install:
  - Missing program, `work` and `cruise`: `result` starts with `Not committed: blt-loop at PATH is missing.`, no `Commit:` result, work tree still has uncommitted changes.
  - No-version script, `work` and `cruise`: `result` starts with `Not committed: blt-loop at PATH gives no version.`, no `Commit:` result, script never called with `_commit`, work tree still has uncommitted changes.

### Contract points

- Point 1: `START_PATH` is set once in `src/loop/main.rs:215-218` from the canonical `self_path`; `detach` at `src/loop/session/process.rs:531-532` uses `start_path()`. Both same-version tests pass.
- Point 2: other-version tests pass for `work` and `cruise`; they check the exact reason, the engine process ends, no end file, no `ended` state, and a new engine after `answer ID again` starts the role and closes the run. The dev-prepare probes confirm the same stop on the prepare path.
- Point 3: `loop_engine_stops_when_program_is_missing` and `loop_engine_stops_when_program_gives_no_version` pass for both modes; the probes confirm both texts on the dev-prepare and closer paths.
- Point 4: `loop_engine_failed_stop_names_a_start_failure_that_is_not_the_program` passes; read `failed_start_stop`, the prepare failure branch and the `process_completed` failed-start branch at `src/loop/engine/driver.rs:1038-1066`: each writes `Reason:` before `Log: none`.
- Point 5: both `takes_result` tests and all four closer tests pass; the closer probes cover missing and no-version programs.
- Point 6: `loop_session_start_refuses_when_program_has_another_version` passes; the manual-start probes cover missing and no-version programs with exit code 2 and the same reason text.
- Point 7: `grep -rn current_exe src/` finds only `src/loop/main.rs:108`.
- Point 8: read the README and handoff text as above; matches.
- Point 9: the three gate commands pass as above.

### Mutants

Mutants ran only in the copy `/config/workspace/Billet/tmp/b292-audit-r2` (removed after), one change at a time, each with only the tests for that point.

- D1 prepare path (new/changed tests): M1 (remove the `check_program` block in `prepare_dev`) failed 3 tests with `dev B1` in the call log; M4 (remove `retired` in `failed_start_stop`) failed `loop_engine_work_does_not_call_other_version_with_dev` at the engine-ended wait.
- D2 closer result path (new/changed tests): M2 (overwrite a good commit result with `Not committed: fixed 0`) failed both same-version closer tests; M3 (write `Commit:` instead of `Not committed:` for another version) failed both other-version closer tests.
- Points without mutants this round: point 1 (same-version rename), point 3 (missing/no-version start) were checked by round-01 mutants and unchanged tests, and point 3 plus the prepare path by probes here; point 7 is a grep rule about code text; point 8 is README/handoff text; point 9 is the gate commands. No mutant is needed for text, documents or configuration.

## Not verified

- Native macOS and Windows runs: only Linux was available; the new tests are `#[cfg(unix)]`, and macOS/Windows behaviour comes from the handoff and platform notes. A run on each system would confirm it.
- The real `__skill install` directory rename gap: the tests and probes replace `bin/loop` by a file rename, not the skill directory rename to a backup and back. During such a gap `check_program` would see a missing program and make the `missing.` stop as the contract says; this was not reproduced.
- `session one` as a caller of `prepare_dev`: read only. Its shared `prepare_dev` path is covered by the engine and manual `session start` probes; a `session one` probe would confirm the caller itself.
- The `Reason: the session wrote no log and no exit code.` branch in `process_completed` (`src/loop/engine/driver.rs:1038-1066`): read only, no direct test; a test with a failed session directory without a log would confirm it.
