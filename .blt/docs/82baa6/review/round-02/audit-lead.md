# Audit: B77, round 02 (lead)

## Verdict

accepted: no findings. D1 and D2 of round 01 are done; all gates pass.

## Code state

`Code:` matches the handoff (HEAD 4edcd50b64ba, diff bddf8be6a73d, untracked e69de29bb2d1). After my mutants (in a copy): `git diff | git hash-object --stdin` = `bddf8be6a73d`, same.

## Findings

None.

## Verified claims

Gates (run in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q`: 11 + 207 passed, 0 failed.

Previous decision:

- D1 (test for the wait after `gh run rerun`): `release_script_waits_for_the_rerun_to_start` (`tests/cli.rs:18274`) read. With `delay-101` = 2 the fake `gh` gives `completed` for 2 `status` calls and keeps attempt 1, then starts attempt 2; the test asserts 1 rerun, 3 `status` calls, 2 `sleep 5`, 2 `gh run watch`. Mutants in a copy in a temporary directory, `cargo test --locked -q --test cli release_script`:
  - lines 68-73 of `packaging/release.sh` deleted (no wait): caught (8 passed, 1 failed: this test, panic at `tests/cli.rs:18278`).
  - `while` loop changed to one `if ... sleep 5` (waits once only): caught (same test fails).
- D2 (README): `README.md:529-534` read in the diff: says to rerun with `gh run rerun ID --failed`, then `gh release view v1.3.0` and `blt-loop archive ID...`, and not to run the script again. Matches steps 6-7 of the same section. Text: no mutant needed.
- `packaging/release.sh` not changed in round 02: its diff is the same as in round 01 (read: `ask`, `watch_run`, seal check).
- Round 01 contract points: their tests pass in the full suite above with the changed fake `gh` (no `delay-ID`, so `gh run rerun` starts the next attempt at once, as before). The round 01 mutants (`-lt 3` → `-le 3`, no flush in `ask`, no seal check, tracked files only) are not run again: the product code did not change.
- Test tool change: the `sleep` stub logs only `sleep 5` and always sleeps 0.01 s; the `cargo` stub's `sleep 0.1` loop still works (full suite passes).
- Contract notes: the contract has no `Contract notes:` IDs; the handoff section is empty. Nothing missing.
- AGENTS.md: no comments in the new code; README text is plain and short.

## Not verified

- Same as round 01: a real terminal reply of `gh run watch` in a real terminal emulator; macOS behavior of `stty -icanon min 0 time 0` and `cat </dev/tty`; a run cancelled by a person (jobs `cancelled`, 0 steps) would be rerun up to 3 times. A real release run would confirm the first two.
