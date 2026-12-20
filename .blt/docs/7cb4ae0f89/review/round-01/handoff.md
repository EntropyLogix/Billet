# Handoff: B229, round 01

## Summary

Points 1, 2 and 3 are closed by tests already in `main`. Point 4 was open. I extended the existing end retry test with a failed output write case. No product code changed.

## Changes

- `tests/cli.rs`: `loop_cruise_end_retry_and_second_reader` has a new `scruise-end-retry-output` case. It writes stdout to a closed Unix socket, checks the call fails, keeps `end`, and does not move `events.offset`. The retry prints the end report and issue id, gives one bell, and removes the run.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. B226 round 04 lead-4 | Closed in B226 round 05. `tests/cli.rs:71642` `loop_cruise_gate_off_while_running_and_gate_on_without_profile_gate` starts a gate with `CRUISE_FAIL_ONCE=gate:claude` (`tests/cli.rs:71660`), takes it out with `--role gate=none`, opens the gate, and asserts only one gate start and no `retry after exit code` or `: failed` in `events` (`tests/cli.rs:71700`). Passes: `cargo test --locked --quiet --test cli loop_cruise_gate_off_while_running_and_gate_on_without_profile_gate`. Break in a copy: change `if !role_present` at `src/loop/engine/driver.rs:957` to `if false`; the test fails at `tests/cli.rs:71700` with `gate ... retry after exit code 1`, exit 101. |
| 2. B226 round 04 lead-5 | Closed in B226 round 05. `tests/cli.rs:71744` `loop_cruise_choice_restart_and_leave_run` keeps `other` live, stops only `id`, adds `id` back with no option, and asserts `roles` has no `# choice` (`tests/cli.rs:71799`) and the row is `running (claude)` (`tests/cli.rs:71802`). Passes: `cargo test --locked --quiet --test cli loop_cruise_choice_restart_and_leave_run`. Break in a copy: seed the no-option add at `src/loop/cruise.rs:981` from the old issue `roles` choice; the test fails at `tests/cli.rs:71799` with `# choice role dev b` still present, exit 101. |
| 3. B228 round 05 lead-2 | Closed by B236 tests. `tests/cli.rs:24434` `loop_cruise_two_fresh_starts_join_one_run` adds the second issue to the live run and asserts `run` has the cruise `run-id` for both IDs (`tests/cli.rs:24490`). `tests/cli.rs:24498` `loop_cruise_fresh_start_joins_live_run_on_shared_issue` also adds the second issue and checks `run-id` in both states (`tests/cli.rs:24598`). Both pass: `cargo test --locked --quiet --test cli loop_cruise_two_fresh_starts_join_one_run` and the fresh-start test. Break in a copy: skip `put_setting(..., "run-id", ...)` at `src/loop/cruise.rs:1006`; both tests fail at `tests/cli.rs:24490` and `tests/cli.rs:24598`, exit 101. |
| 4. B228 round 04 lead-3 | Open; extended `tests/cli.rs:23462` `loop_cruise_end_retry_and_second_reader`. The new case at `tests/cli.rs:23498` fails the output write with a closed Unix socket. It asserts nonzero exit, `end` stays, `events.offset` stays equal to `offset_before` (`tests/cli.rs:23524`), and the retry prints `Run ended: 1 issue: 0 closed, 1 stopped`, contains the issue id, rings once, and removes the run. Passes: `cargo test --locked --quiet --test cli loop_cruise_end_retry_and_second_reader`. Break in a copy: swap `write_offset` before `write_cruise_end_output` at `src/loop/engine.rs:1461-1462`; the test fails at `tests/cli.rs:23524` (`a failed output write moved the end offset`), exit 101. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: pass.
- `cargo clippy --locked --all-targets --quiet --target x86_64-pc-windows-msvc -- -D warnings`: pass.
- `cargo test --locked --quiet`: pass (14 lib, 80 bin, 887 CLI passed, 1 ignored, 23 prompt).
- `cargo +1.89 test --locked --quiet`: pass (same counts).
- `git diff --check`: pass.
- `cd /config/workspace/Billet-b229 && blt-loop fingerprint`: `HEAD deca849801018ae846e30fff3c510ba3a8f92ef6 diff db40e012493d untracked e69de29bb2d1`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b229
Branch: b229-close-the-test-gaps-that-audits-found-in-cruise-and-roles
Fingerprint: HEAD deca849801018ae846e30fff3c510ba3a8f92ef6 diff db40e012493d untracked e69de29bb2d1
Change: c24f96e7b3f27de61a858d877ac066f2993c9fb4
Change base: deca849801018ae846e30fff3c510ba3a8f92ef6
Change tree: 86ac153de4408a5638720e25f31df43fd7286c93
