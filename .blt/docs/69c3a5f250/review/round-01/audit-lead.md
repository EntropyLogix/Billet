# Audit: B237, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B237` reported that the code matches the handoff: HEAD `f6f7383cf0295305d50595c9ecf36d80ac7021a8`, diff `51ce4bcb69a1`, untracked `e69de29bb2d1`. The worktree contains the three handoff files only.

## Findings

### lead-1 (P2) The state-write test does not catch removal of the Unix lock

- Kind: normal use
- Where: `tests/cli.rs:69727-69744`; `src/loop/session_state.rs:230-267,615-623,873-889`
- Problem: the test is intended to prove that concurrent writers cannot remove each other's fixed temporary files. In a copy of the worktree, removing the `set_run_value` directory lock left `loop_engine_accepted_closed_repeat_runs_have_one_start_per_role` passing in four runs on Linux. The handoff's three macOS runs prove the current code, but the test does not fail for this likely regression on the local Unix target.
- Reproduce: copy the worktree to `/tmp/b237-mutant`, delete `let _lock = lock_write_dir(&self.dir)?;` from `src/loop/session_state.rs`, then run `cargo test --locked --test cli loop_engine_accepted_closed_repeat_runs_have_one_start_per_role` four times. Each run passes.
- Expected: a deterministic concurrency test fails when the per-directory lock is removed and passes with the submitted code, including on the macOS target that exposed the bug.

## Verified claims

- The first test passes locally: `cargo test --locked --test cli loop_cruise_role_lists_usage_limit_and_agent_identity` passed.
- The second test passes locally: `cargo test --locked --test cli loop_engine_accepted_closed_repeat_runs_have_one_start_per_role` passed.
- The failure-injection tests selected by the handoff passed: four tests in `cargo test --locked --quiet --test cli loop_cruise_failed_`.
- The prompt and snapshot tests passed: 23 tests in `cargo test --locked --quiet --test loop_prompts`.
- The gates passed: `cargo fmt --all -- --check`, Linux clippy with `-D warnings`, Windows-target clippy with `-D warnings`, `cargo test --locked --quiet` with 14, 80, 887 passed and 1 ignored, `cargo +1.89 test --locked --quiet` with the same counts, and `git diff --check`.
- Test 1's change has no product behavior point for a product mutant. The gate-file ordering is checked by the target test and the handoff's three macOS runs.
- Test 2's lock removal mutant was run in a temporary copy. It was not caught by four local target-test runs. This is lead-1.
- Missing files and empty files were not used here because the change only serializes writes to state paths whose parent directories are created by their callers.
- Unreadable files and files not made by the tool were not used here because the change does not alter file discovery, parsing, or provenance checks.
- A tool failing during a change was checked by the failure-injection tests listed above.
- Parallel work was checked by the two target tests and the full suite. The lock covers `set_value`, `set_run_value`, `publish_writes`, progress writes, and queue writes.
- Submodules, nested checkouts, renames, and long histories were not used here because the change does not traverse the repository or inspect Git history.
- Another OS was not run locally. Windows-target compilation passed, and the handoff reports three macOS runs for each target test.
- Case-insensitive file systems and long state paths were not used here because state paths are derived from a root hash and fixed names. A run started or stopped in the middle was covered by the existing full suite and failure-injection tests, not by a new probe.

## Not verified

- The lock-removal mutant was not run on billet-mac. Running that mutant there would confirm whether the existing stress test fails reliably on the affected platform.
- Runtime behavior on Windows and on a case-insensitive file system was not exercised. The Windows-target clippy gate only checks compilation.
