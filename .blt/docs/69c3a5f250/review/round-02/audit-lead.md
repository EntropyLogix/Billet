# Audit: B237, round 02 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B237` reported that the code matches the handoff: HEAD `f6f7383cf0295305d50595c9ecf36d80ac7021a8`, diff `0110cf253dac`, untracked `e69de29bb2d1`. The worktree has the three handoff changes only.

## Findings

None.

## Verified claims

- Previous decision D1 is done. `tests/cli.rs:69730-69788` starts eight gated `session stop` writers against one 4 MiB state file, releases them together, checks every exit status, and checks `state=stopped` and the `roles` link. The lock-removal mutant failed at `tests/cli.rs:69773` with `blt-loop: No such file or directory (os error 2)`, while the submitted test passed.
- The test-1 order fix is present at `tests/cli.rs:71506-71536`. The agent waits for `identity-limit-open`, and the test creates that file after the running identity assertion. The target test passed locally.
- The test-2 product fix is present at `src/loop/session_state.rs:231-267,615-623,873-889` and `src/loop/engine.rs:326-331,446-454,1805-1809`. Unix state writers lock their parent directory, multi-path writes lock sorted directories, and `set_run_value` holds one lock while publishing both state files. The target test passed locally.
- The macOS log named by the handoff exists at `tmp/remote/billet-mac-20261221-062819.log` and records three passing runs of each target test.
- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings` passed.
- `cargo test --locked --quiet` passed with 14, 80, 887, and 23 tests passed, one ignored, and no failures.
- `cargo +1.89 test --locked --quiet` passed with the same counts.
- `cargo package --locked --allow-dirty --target-dir target/package-check` passed. The uncommitted worktree caused the default package command to reject the tree before packaging, so `--allow-dirty` was required for this read-only audit.
- `git diff --check` passed.
- Missing, unreadable, empty, or tool-created files were not used here because D1 only changes serialization of existing state files. The target test creates the state directory and file before starting writers.
- A tool failure during a change was covered by the existing failure-injection tests in the full suite.
- Parallel work and a run stopped by concurrent writers were checked by `engine_state_write_race` and the target test.
- Submodules, nested checkouts, renames, long histories, another Git version, case-insensitive paths, and long paths were not used here because these changes do not traverse Git or derive variable-length repository paths.
- Another OS was covered by the Windows-target clippy gate and the recorded macOS log. The lock branch is `#[cfg(unix)]`.
- A run started or stopped in the middle was covered by the repeated engine test and the full suite.
- Mutant: removing the `set_run_value` directory lock fails the new race test. No mutant was needed for the gate-file test because it has no product behavior point.
- The handoff has no contract-note IDs. No contract note is missing or unfinished.

## Advice

- D1, concurrent state-write regression: accepted, with the lock-removal mutant failing.
- Test 1, macOS ordering: accepted as a test-only ordering fix.
- Test 2, macOS state race: accepted as a Unix product fix with Windows code unchanged.
- Scope and gates: accepted. Start `blt-loop close B237`.

## Reports used

Round 02 handoff and round 01 lead report and decision. No other round-02 report was finished.

## Not verified

None.
