# Audit: B77, round 01 (lead)

## Verdict

changes needed: 2 findings (P3). The behavior matches the contract; all gates pass.

## Code state

`Code:` matches the handoff (HEAD 4edcd50b64ba, diff 8508c4527d63, untracked e69de29bb2d1).

Incident: my first two mutants ran in the worktree, not in a copy (`rsync` was missing, so the `cd` to the copy did not run). `packaging/release.sh` was changed for about one minute and then restored from a copy made before. Checked after: `cmp` with the copy: same; `git diff | git hash-object --stdin` = `8508c4527d63`, the handoff fingerprint; `blt-loop status B77`: `Code: matches the handoff`. All other mutants ran in a copy in a temporary directory.

## Findings

### lead-1 (P3) No test proves that the script waits for the rerun to start

- Where: `packaging/release.sh:68-73` (the `status` wait after `gh run rerun`); tests `tests/cli.rs:18210-18339`.
- Problem: in the fake `gh`, `gh run watch` gives the outcome of the new attempt at once, so the wait loop does not change any result. With the real `gh`, without the wait, `gh run watch` can see the old failed attempt, and the script then runs `gh run rerun` on a run that is in progress and stops with `cannot rerun`. The contract says "wait again".
- Reproduce: in a copy of the worktree, delete lines 68-73 of `packaging/release.sh` and run `cargo test --locked -q --test cli release_script`: `8 passed; 0 failed`.
- Expected: a test fails when the wait for the rerun to start is removed (for example: the fake `gh` keeps the status `completed` and the old outcome for some `gh run view` calls after `gh run rerun`).

### lead-2 (P3) README does not say how to finish after a manual rerun of the tag run

- Where: `README.md`, Releases, paragraph "If the run of the tag failed with no runner, do not delete the tag ..." (worktree `README.md:529-530`).
- Problem: after the script stops on the tag run, the person reruns the jobs, but README does not say what is still to do: steps 6-7 (`gh release view v1.3.0`, then `blt-loop archive ID...` for the issues of the release). Running the script again stops at step 1 with `tag v1.3.0 exists`.
- Reproduce: read the paragraph; read `packaging/release.sh:94-96` and `:142-146`.
- Expected: README says that, when the rerun passes, the person runs `gh release view v1.3.0` and archives the issues of the release, and does not run the script again.

## Verified claims

Gates (run in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q`: 11 + 206 passed, 0 failed.

Contract points:

- No-runner rerun, script goes on (ci, trial, tag): `release_script_reruns_jobs_with_no_runner`, asserts read. Real `gh` (2.45): `gh run view 47203698995 --json jobs --jq "$failed_jobs"` (the query from the script) on the 1.4.0 `ci.yml` run prints `no runner: check (macos-latest)`; that job has conclusion `cancelled` and 0 steps, so the query also takes `cancelled`. `gh run view ... --json status --jq .status` works (`completed`).
- At most 3 reruns, then stop with the run ID and the command: `release_script_stops_after_three_reruns_with_no_runner`. Mutant `-lt 3` → `-le 3`: caught (this test fails).
- A failed step stops with no rerun: `release_script_stops_without_rerun_when_a_step_failed`. Not mutated by me: the handoff's mutant covers it, and the code (`grep -qv '^no runner: '`, line 60) was read.
- Wait for the rerun: mutant "no wait" (lines 68-73 deleted): not caught → lead-1.
- `ask` drops earlier input and reads `/dev/tty`: `release_script_ask_drops_input_typed_before_the_question`. Mutant "no flush" (`cat </dev/tty >/dev/null` deleted): caught.
- No terminal → `no terminal to confirm`: `release_script_ask_needs_a_terminal`, asserts read. No mutant: one fixed message, the test runs under `setsid` with no terminal.
- Seal step check: `release_script_seal_stops_on_changes_made_after_the_check`. Mutants "no check" (lines 126-128 deleted) and "tracked files only" (`--untracked-files=no`): both caught.
- `Seal release` commit has only the `blt release` files: `release_script_reruns_jobs_with_no_runner` asserts `git show --name-only` = `.blt/sealed`.
- README, when to rerun and when to delete the tag: read; present. Gap → lead-2.
- AGENTS.md: no comments added in the code; README text is short and plain.

## Not verified

- A real terminal reply (from `gh run watch`) in a real terminal emulator: only `junk` typed in a pty was tested. A run of the script with a real terminal would confirm it.
- macOS: the new tests are Linux only; `stty -icanon min 0 time 0` and `cat </dev/tty` on macOS were not run.
- A run that the person cancels while its jobs wait for a runner has jobs `cancelled` with 0 steps; by the query, the script would rerun it (up to 3 times). Not run against GitHub; seen only from the query and the 1.4.0 job data. Not in the contract.
