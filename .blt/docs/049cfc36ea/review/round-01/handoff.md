# Handoff: B304, round 01

## Summary

Fault 1 is a test fault, not an engine fault. In cruise mode the test starts the run with `navigate cruise ID` (`BLT_LOOP_WAIT=1`) and waits for the command to end before it looks at the launch marker. On the Mac this command took about 5.5 s; the engine pause is 2.5 s. So the pause was over and dev had started before the test replaced the program. The engine then stopped at the next launch (lead) with the right reason. The fix: the engine has a test gate before each launch (`BLT_LOOP_TEST_LAUNCH_GATE`); the test holds the engine there, replaces the program, and only then opens the gate. It waits for a sign (`ready` file), not for a time.
Fault 2: the test helper `day_file_of` built `talks/NAME` with `/`; now `Path::join`.

## Changes

- `src/loop/engine/driver.rs:752`: `pause_before_launch` first calls `engine::pause_at_gate("BLT_LOOP_TEST_LAUNCH_GATE")` (existing gate helper: writes `ready`, waits for `open`). No change without the env value.
- `tests/cli.rs:89188` new `run_held_at_launch`: starts `work ID` or `navigate cruise ID` with the gate, waits for `ready`, waits for the start command to end, asserts no agent call (`cruise-calls` missing), runs the replacement, opens the gate.
- `assert_engine_stops_on_program` and `assert_engine_replaced_program_starts_roles` use it in place of the 2.5 s marker window (same case group: replacement after the timed window, same helper `start_run_at` and marker). The other `start_run_at` users (role already running) do not depend on the window and did not change.
- `src/loop/navigate/talk.rs:3307`: `dir.join("talks").join(format!(...))`.
- No assertion removed or weaker; `assert!(!s.root.join("cruise-calls").exists())` stays, and one more check of it is in `run_held_at_launch`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Cause of 1, with proof | Probe with time logs (temporary, removed) in the test and in `pause_before_launch`/`program_changed`; Mac log `tmp/remote/billet-mac-20261224-201010.log`. `cruise other`: start-run …447987, engine check dev Ok …449537, pause …451099–…453625, check dev Ok …453632 (dev started), command returned …453566, marker seen …453566, replaced …453651, check lead Err(version 0.0.0) …455959; `cruise-calls`: `dev claude B1`. Same in `cruise noversion` and `cruise missing`. All `work` cases: command returned in ~1 s, replaced in the pause, check dev Err, `cruise-calls` empty. So the engine checks before each launch; the test was late. |
| Old test fails on the Mac | Same log: the 3 tests fail at tests/cli.rs `assert!(!s.root.join("cruise-calls").exists())`. |
| New test finds an engine fault | Probe: moved `program_changed` before `pause_before_launch` in driver.rs (restored after). `cargo test --locked --test cli loop_engine_` on Linux: 4 FAILED (`loop_engine_{work,cruise}_stops_on_other_version_after_install`, `loop_engine_stops_when_program_gives_no_version`, `loop_engine_stops_when_program_is_missing`) at tests/cli.rs:89317 (stop reason). |
| Mac `loop_engine_` 5 of 5 | `remote-test.sh billet-mac … 'for i in 1 2 3 4 5; do cargo test --locked --test cli loop_engine_ \|\| exit 1; done'`: 5 × `114 passed; 0 failed`, exit 0, log `tmp/remote/billet-mac-20261224-201615.log`. |
| Windows test fails without fix | `CLEAN=1 remote-test.sh billet-win … cargo test --locked --bin blt-loop talk::tests::refresh_keeps_an_old_day_file_it_cannot_read`: FAILED at `src\loop\navigate\talk.rs:3493`, log `tmp/remote/billet-win-20261224-202653.log`. |
| Windows talk tests pass | `remote-test.sh billet-win … cargo test --locked --bin blt-loop talk::`: `40 passed; 0 failed`, the test is `ok`, log `tmp/remote/billet-win-20261224-202610.log`. |
| Linux gates | see Checks run. |
| No assertion removed or weaker | `git diff tests/cli.rs`: only the start and replace lines changed; all assertions stay. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check`: ok.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked`: exit 0 (cli 1122 passed, 1 ignored; all other binaries ok).
- `cargo package` not run: no packaging change.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b304
Branch: b304-make-the-engine-install-tests-pass-on-macos-and-the-day-file-test-on-windows
Fingerprint: HEAD 6b570c103cb87b93c91f7a21455ceb4f3cf9318c diff 5fef081dbf15 untracked e69de29bb2d1
Change: d10ce6010caf1e09d698e61118b5f1e24e1b9ec1
Change base: 6b570c103cb87b93c91f7a21455ceb4f3cf9318c
Change tree: e838b3be8171dde450f32bf2a8ab71b3cac90af1
