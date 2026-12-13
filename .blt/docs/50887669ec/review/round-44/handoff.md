# Handoff: B129, round 44

## Summary

Stage 12 is in `b7bb02d`. Stage 13 ports `work` and `session` to Rust and turns on the hand-off for both. The local gates pass. Stage 13a and stage 14 did not start.

## Changes

- Record the stage 13 cases from `git archive v1.5.0 loop` before the port.
- Port work runs, role checks, session files, agent calls, questions, reports, stop, probe, and the automatic closer commit. `session start` uses the same start check as open-issue `Next:`.
- Use a Unix process group and a Windows Job Object to stop the session tree. Start the worker and wait for it to publish its PID before showing it to the caller.
- Keep the shell code as a reference. No commit, push, CI run, or install from the branch.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: `work` usage, runs, and profiles | `work/usage`, `work/run`, `work/profile`, and `work/refusals` check exact output and files: bad args, new and attached runs, `--profile`, `--rounds`, stop and restart, bad config, failed `blt show`, and a one-role run that `work` cannot take over. |
| D1: `session` usage and forms | `session/usage`, `session/one`, `session/probe`, and `session/worker` check usage, run and profile checks, the probe marker and log tail, `_run` for all three stubbed agents, wait with failed, gone and stopped sessions, pending questions, answer refusals, and `_commit` with no files or a failed load. |
| D1: P5 and QC | `session/start-status` and `session/start-status-e1` pair `status` and `session start` on the same registry and state. B4/B5/B6 leave out a busy, ended, or stopped optional role. B7 leaves out a capped contract audit. B9 keeps dev in `Next:` despite a running developer. B12 omits the extra hint with no extra role; B14 shows the report and refuses a repeat; B15 shows the decision before the report; B16 shows just the lead with the report but permits the failed extra to reach launch. |
| D1: real agent start, answer, wait, stop, signal | `tests/cli.rs:11525` asserts exact agent arguments, question bytes after an answer, exit status, wait while the agent runs, and stop of the parent and child. `tests/cli.rs:13197` sends a kill signal after both PIDs exist, reports `gone`, and refuses a repeat. It passed 20 runs alone on Linux. |
| D1: closer hook | `tests/cli.rs:19139`, `:19262`, and `:19396` check a failed registry commit, a commit on exit, and cases where the branch steps are still left or the agent asks a question or is stopped. |
| D1: tool failures and run records | `session/start-status` checks a missing run and a stopped run; `work/refusals` and `session/worker` check `blt show` failure; `session/worker` checks the exit from a failed agent. The cases with no Git repository use a failed Git top lookup. An empty run file, a foreign run file, and a Git failure after a successful start were not checked as separate cases. |
| D1: Windows paths and stop | The Windows target compiles the plain-path and Job Object paths. No Windows or macOS run was made in this session. Windows end-to-end process stop was not checked. |
| D1: written cases | `work/refusals-e1-rust` leaves out the shell line for a run path that is a directory. `session/one-e1-rust` leaves out `mkdir` lines for a blocked questions path. `session/start-status-e1-rust` leaves out `mkdir` and `cat` lines for blocked session or question paths and for missing roles. Their `-e1` cases keep the 1.5.0 recording; stdout, exit codes, other stderr, and file deltas stay the same (E1). |
| D1: recording gaps | The real detached start and resume and stop of a live tree are tested in CLI, not recorded as goldens: background writes can race the file snapshot. The closer commit paths are also tested in CLI. The goldens do not cover every refusal branch, including all contract role gate shapes or all repeat sequences. |
| QA: caught mutants | `work/profile` caught ignoring the profile round limit. `loop_records_the_parts_the_run_and_the_supervisor` caught dropping the run stamp. `loop_session_does_not_start_a_gone_role_again` caught allowing a gone role again. `loop_session_one_ends_its_run_when_the_start_fails` caught leaving a failed one-role run active. `loop_sessions_run_the_agents` separately caught dropping the answer heading and replacing `stopped` by exit 0. `loop_closer_session_exit_one_b71_order_unmerged_left_steps_stopped_and_question` caught skipping the branch clean-up guard. `loop_session_starts_the_contract_auditor` caught inverting the repeat gate. Other paths do not all have a run mutant. |

## Contract notes

QC settles P5: use the 1.5.0 review `Next:` bytes. The port keeps that rule and lets a failed extra auditor retry.

## Checks run

- `BLT_LOOP_GOLDEN=record BLT_LOOP_GOLDEN_RECORD_PREFIX=work/ cargo test --locked --quiet --test loop_golden loop_goldens -- --exact` and the same command with `session/`: passed before the port.
- `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, and `git diff --check`: passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: 577 tests passed each. After enabling the two usage recipes for hand-off, a separate shell and hand-off replay of both passed; no product code changed.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: passed.
- `PATH=/config/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:/usr/bin:/bin cargo test --locked --quiet --test cli`: 488 passed with no `blt` on `PATH`.
- Isolated Linux probes: the gone-role test passed 20 of 20; eight mutants failed the named checks. Probe files removed and worktree status checked.

## Disputed

None after QC.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD b7bb02dd7f0443b63d4f99bcf21b6acc6a35c7b3 diff b7aae54e8e89 untracked 26f9ff9fd6e6
