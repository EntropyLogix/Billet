# Audit: B153, round 01 (lead)

## Verdict

accepted: no findings.

## Code state

`Code:` line of `blt-loop audit B153`: matches the handoff (HEAD f2e5ef4a1e48, diff 2d329b3a93b4, untracked e69de29bb2d1). Branch base is f2e5ef4 (`git merge-base HEAD main`). The only change is `tests/cli.rs` (5 lines in, 1 out; `git diff --stat`).

## Findings

None.

## Verified claims

- Change point 1 (macOS skips only the script-name line-break case): read `tests/cli.rs:11954-11958` in the worktree. `("O'Brien", "loop")` is always in `cases`; `("O'Brien\n", "loop\n")` is pushed only when `!cfg!(target_os = "macos")`. The loop body is the same as before (`git diff`). No comment added (AGENTS.md).
- Change point 2 (note on B129): `blt show B129` has the dev note of 2026-12-09 14:05:34 naming the test, macOS and the port, and a navigator note of 14:03:40 with the same request.
- Gates, run by me in the worktree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q`: 13 + 430 passed, 0 failed, exit 0.
- Mutants (in a copy of the tracked files in a temporary directory, only this test run):
  - On Linux the line-break case still runs: mutant in `loop/bin/loop` `resolve` (readlink output without the `printf .` guard, so a final line break of a link target is lost). The test fails (`tests/cli.rs:7803`). Caught.
  - Same mutant with the condition changed to `!cfg!(target_os = "linux")`, so Linux acts as macOS: the test passes. This shows the skip removes only the second case, and this gap is the one sent to B129.
  - With the skip active, the first case still checks quoting: mutant removes the `'` escaping in `quote` and `quote_literal`. The test fails (`tests/cli.rs:7803`). Caught.
- First-round kinds:
  - files: not used here, because the change is test-only and touches no file handling.
  - a tool that fails in the middle: not used here, because no product code changed.
  - work at the same time: not used here, because only one test changes; `git diff` shows no other file.
  - the repository (submodules, nested checkouts, renames, long histories): not used here, because the test makes its own repository and the change only picks the cases.
  - the system: checked by a probe on Linux (the cfg mutant above acts as macOS). Not run on macOS itself, see "Not verified".
  - a run started again or stopped: not used here, because the test is run new each time and makes its own temporary directories.
- Not in scope, no finding: on macOS the skipped case also removed the directory `O'Brien\n` with a plain script name. The contract names the whole case for skipping, and keeps only the other cases. `loop_renamed_command_next_starts_design_from_a_script_with_a_line_break` (`tests/cli.rs:12035`) still runs a directory with a line break (`O'Brien\ncopy`) and a script `loop\n` without a link on every system.

## Not verified

- CI green on all three systems (`Done when`): needs a CI run on main after merge. `gh run list --workflow ci` shows no ci run for 100b4e6, so I could not read the macOS failure log. To confirm: after merge, `gh run list --workflow ci --branch main` shows success for macOS, Linux and Windows.
- Cause on macOS: no macOS here. The other test with `loop\n` but no link is said to pass on macOS, so the loss may come from the link step (`readlink`). The B129 notes say only "a script name that ends in a line break". To confirm: the macOS log of the failing run, or a run on macOS.
