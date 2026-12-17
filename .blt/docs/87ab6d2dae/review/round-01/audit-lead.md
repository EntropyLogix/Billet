# Audit lead: B181, round 01

Code: matches the handoff (HEAD 473ed1d, diff 532dec2e777d). Reports used: lead only (no other auditors).

## Verified claims

- Diff read: `tests/cli.rs` only; `start_new_session` (setsid in pre_exec) replaces `.process_group(0)` in `output_with_limit`; `session_pids` + `add_session` in `stop_processes` before SIGTERM, before the SIGKILL check and before SIGKILL. All `#[cfg(unix)]`, so Windows is unchanged.
- Linux: `cargo test --locked --test cli output_with_limit` -> 1 passed. `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0 (run by me). Full `cargo test` not rerun; handoff claim taken from the log below.
- Mac: log `tmp/remote/billet-mac-20261217-055141.log` has 5 lines `test result: ok. 1 passed`; log `...055327.log` has `584 passed; 0 failed` for cli and `23 passed` for loop_prompts. Done when 1 (billet-mac part) confirmed from logs.
- Cause (Done when 2): present in the handoff. Not reproduced by me (no Mac access); consistent with the code: the new-group child is reparented to 1, has no `BLT_TEST_PROC_TAG` visible, so neither `descendant_pids` nor `tagged_processes` find it. Session lookup does not need either.
- Edge cases (first round): missing/unreadable/empty files: not used here, no files read. Tool failing mid-change: not used here, test-only code; `setsid` failure returns the error from `spawn`. Parallel work / other loops: not used here, the change is local to one test helper. Submodules, renames, long histories: not used here. Other OS: Windows code is cfg-excluded (read); macOS checked by the logs; case-insensitive file systems: not used here. Run started again or stopped: checked by reading: `stop_processes` is idempotent per call; session ids are looked up again before each kill step.
- Mutant (contract point: the child is stopped): `add_session` made a no-op in a copy in `tmp/`. `output_with_limit_stops_child_that_keeps_stdout_open` on Linux still passed (survived). Copy deleted.

## Findings

### lead-1 (P3, normal use)
Place: `tests/cli.rs` `add_session`; test `output_with_limit_stops_child_that_keeps_stdout_open`.
On Linux the test passes without `add_session` (mutant above), because the env tag finds the child there. The fix is only proven by the Mac logs. Expected: nothing to change; the test already is the guard on macOS and CI runs macos-latest. Recorded for information; no rework.

## Not verified

- CI on all three systems: not run in this session (handoff says so). Confirm with the CI run after merge.
- Mutant on Mac: needs `tmp/remote-test.sh billet-mac` on a mutated copy; not run.
- Cause on Mac by my own probe: no access to billet-mac from here.

## Verdict

accepted
