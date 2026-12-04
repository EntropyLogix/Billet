# Handoff: B77, round 01

## Summary

`packaging/release.sh` reruns the failed jobs of a run when every failed job ran no step (at most 3 reruns for one run), reads each answer from `/dev/tty` after it drops input typed before the question, and checks the tree again just before `blt release`. README.md, Releases, says this and when to rerun and when to delete the tag. Six new tests with a fake `gh`. Nothing is committed.

## Changes

- `packaging/release.sh:14-23` `ask`: stops with `release: no terminal to confirm` when `/dev/tty` does not open; saves the terminal mode, sets `-icanon min 0 time 0`, reads and drops waiting input with `cat </dev/tty`, sets the mode back, prints the question, reads the answer from `/dev/tty`.
- `packaging/release.sh:46-75`: `wait_run` calls the new `watch_run`. When `gh run watch ID --exit-status` fails, `watch_run` reads `gh run view ID --json jobs --jq "$failed_jobs"`. A failed job is a job with a conclusion that is not empty, `success`, `skipped` or `neutral`. Each failed job is printed as `no runner: NAME` (no steps) or `failed: NAME`.
  - No failed job, or any `failed:` line: stop with `release: the WORKFLOW run ID failed`.
  - Only `no runner:` lines: print `release: no runner for the WORKFLOW run ID; rerun N of 3`, run `gh run rerun ID --failed`, wait until `gh run view ID --json status` is no longer `completed` (up to 60 × 5 s), and watch again. When 3 reruns are done and the run fails with no runner again: stop with `release: the WORKFLOW run ID had no runner after 3 reruns; rerun it with: gh run rerun ID --failed`.
  - The wait for the rerun to start uses `status`, not `attempt`: `gh` 2.45 (here) has no `attempt` field in `gh run view --json`.
- `packaging/release.sh:125-128` Seal step: `git status --porcelain` just before `blt release`; with changes, stop with `release: the tree has changes:` and the porcelain lines (file names).
- `README.md`, Releases: step 5 says the check; new paragraphs on the terminal answer, the no-runner rerun (at most 3), and the tag: with no runner rerun the failed jobs and do not delete the tag; delete the tag only when the code failed.
- `tests/cli.rs:17971-18339`: fake `gh` (`RELEASE_GH`), fixture `release_run`, runner `ReleaseRun::run` that drives the script in a pseudo-terminal with `script -qec` and answers `y` to each `[y/N] `, and six tests. The fake `gh` gives job JSON per attempt and filters it with the real `jq -r` and the query from the script. `cargo` and `blt` are stubs; `origin` is a local bare repository.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| No-runner run is rerun and the script goes on when the rerun passes (all three runs) | `release_script_reruns_jobs_with_no_runner` (`tests/cli.rs:18210`): runs 101 `norunner pass`, 201 `norunner norunner pass`, 301 `norunner pass`; asserts exit 0, `no runner: check (macos-latest)`, `rerun 1 of 3`, `Next: blt-loop archive B1`, and 1/2/1 calls of `gh run rerun ID --failed`. Mutant "no rerun" (`[ -n "$jobs" ] ||` → `false ||`): this test fails. |
| After 3 failed reruns the script stops and prints the rerun command | `release_script_stops_after_three_reruns_with_no_runner` (`tests/cli.rs:18251`): exit 1, message with `gh run rerun 101 --failed`, 3 reruns, 4 watches, no `gh workflow run`. Mutant "no limit" (`[ "$reruns" -lt 3 ] ||` → `true ||`): this test fails. |
| A failed step stops the script with no rerun | `release_script_stops_without_rerun_when_a_step_failed` (`tests/cli.rs:18273`): one job failed in a step and one with no runner; exit 1, `failed: check (ubuntu-latest)`, `release: the ci.yml run 101 failed`, no `gh run rerun`. Mutant "no step check" (`grep -qv ...` → `false`): this test fails. |
| `ask` takes `y` when other input came before the question | `release_script_ask_drops_input_typed_before_the_question` (`tests/cli.rs:18286`): `junk` is typed (no newline) while the `cargo package` stub holds; the stub goes on only after the terminal echoes `junk`; then `y`; asserts exit 0, no `not confirmed`. Mutants: old `ask` (read from standard input, no flush) and "no flush" (`cat </dev/tty >/dev/null` removed): this test fails with both. |
| With no terminal, stop with "no terminal to confirm" | `release_script_ask_needs_a_terminal` (`tests/cli.rs:18299`): `setsid -w sh packaging/release.sh VERSION` with `y\n` on standard input; exit 1, `release: no terminal to confirm`, last call `cargo package --locked`. Old `ask` mutant: this test fails. |
| A change after the first check stops the seal step | `release_script_seal_stops_on_changes_made_after_the_check` (`tests/cli.rs:18327`): the fake `gh run watch 201` writes `.blt/new.md`; exit 1, `release: the tree has changes:`, `?? .blt/new.md`, no `blt release` call, last commit `Initial`, no tag. Mutant "no seal check": this test fails. |
| The `Seal release` commit has only the files that `blt release` changed | `release_script_reruns_jobs_with_no_runner` (`tests/cli.rs:18234-18241`): last subject `Seal release VERSION`; `git show --name-only --format= HEAD` is `.blt/sealed\n` (the only file the `blt release` stub changes). |
| README.md says when to rerun and when to delete the tag | Read: README.md, Releases, paragraphs after step 7. Not tested by assertion. |
| `failed_jobs` query works in `gh` | Not verified with real `gh` (needs GitHub). Tested with `jq` 1.7 in the fake `gh`; `gh --jq` uses its own jq engine. |
| Behavior on macOS | Not verified: the new tests run only on Linux (`#[cfg(target_os = "linux")]`); they need util-linux `script` and `setsid`, and `jq`. |

## Contract notes

## Checks run

- `cargo fmt --check`: ok.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0, no output.
- `cargo test --locked -q`: 11 + 206 passed, 0 failed.
- `cargo test --locked -q --test cli release_script` 5 more times: 8 passed each time (pty tests, about 0.7 s).
- Mutants: each run on a changed `packaging/release.sh` in the worktree, restored from a copy after the loop; `cmp` with the copy: same. Results in Evidence.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b77
Branch: b77-make-the-release-script-rerun-no-runner-jobs-and-read-y-from-the-terminal
Fingerprint: HEAD 4edcd50b64bad5dcf1196ae2a679b149431bb822 diff 8508c4527d63 untracked e69de29bb2d1
