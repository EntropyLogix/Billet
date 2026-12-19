# Audit: B204, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` from `blt-loop audit B204`: matches the handoff (HEAD c80d774f70bb030e27e7a8f0f4827c5bda61333a diff 19d44658092e untracked e69de29bb2d1). The worktree `/config/workspace/Billet-b204` has 3 modified files: `src/hold.rs`, `src/loop/session_state.rs`, `tests/cli.rs`. `git diff` against the merge base `c80d774` has 232 lines added and 32 removed; there are no untracked work files. Main moved to `5981314` after the base; see Verified claims. No other auditor report is in this round.

## Findings

### lead-1 (P2) The contract's `CLEAN=1` macOS run was not done

- Kind: normal use
- Where: `.blt/docs/3a75d563d5/review/round-01/handoff.md:42`, `/config/workspace/Billet/tmp/remote-test.sh`
- Problem: The contract says `Done when: CLEAN=1 tmp/remote-test.sh billet-mac /PATH/OF/WORKTREE passes all tests`. With `CLEAN=1` the script sends only the commit at `HEAD`, not worktree changes. `HEAD` is `c80d774` (the base, before the fix) and the 3 fix files are uncommitted. The handoff ran the mac suite without `CLEAN=1` and says so. The log header is `code: c80d774 + worktree changes`. Thus the exact done condition is not met; the mac pass covers the worktree, not the clean commit.
- Reproduce: `git -C /config/workspace/Billet-b204 status --short` shows the 3 modified files; `git -C /config/workspace/Billet-b204 rev-parse --short HEAD` gives `c80d774`; `head -1 /config/workspace/Billet/tmp/remote/billet-mac-20261218-212158.log` shows `code: c80d774 + worktree changes`; `sed -n '1,60p' /config/workspace/Billet/tmp/remote-test.sh` shows `CLEAN=1` skips the worktree copy. The clean log `/config/workspace/Billet/tmp/remote/billet-mac-20261218-201513.log` ran `code: c80d774 only` and failed 18 tests.
- Expected: a `CLEAN=1` mac run passes on a commit that includes the fix, or the person changes the done text to the worktree-changes run and/or asks for a commit. No code change is needed for this point.

### lead-2 (P2) No test or probe proves the macOS zombie check

- Kind: normal use
- Where: `src/hold.rs:33-59`, `tests/cli.rs`, `handoff.md:40`
- Problem: The new macOS branch returns false for status `SZOMB`. The handoff says "Not separately probed with a zombie on mac". No test makes a zombie process or checks `pid_running`/a session place for one: `grep -n "zombie\|SZOMB" tests/cli.rs` has no match, and `SZOMB` only appears in `src/hold.rs`. On Linux this branch is not compiled, so the Linux suite passes with or without it. Mutant M3 (remove the macOS `#[cfg]` block) cannot fail a test in this repository; the mac log on main had no zombie test failure, and the 18 failures there were timing or helper failures.
- Reproduce: in a copy, remove or invert the block at `src/hold.rs:33-59`; run the tests for this point. No test names a zombie or `SZOMB`; the Linux suite does not compile the branch. The handoff has no mac zombie probe.
- Expected: a test that makes a zombie child process on macOS and asserts `billet::hold::pid_running` returns false for it and true for a live process (and that a session with that pid frees its place). The test passes with the code and fails with M3. If a mac probe is used, record its command and result in the handoff.

### lead-3 (P2) `root_hash` cache changes Linux and Windows behavior

- Kind: normal use
- Where: `src/loop/session_state.rs:159-176`
- Problem: The contract asks to fix macOS "with no change on Linux and Windows". The cache is not restricted to macOS. On all systems `root_hash` now skips later `git hash-object` calls; on Linux a probe counted 35 `hash-object` calls with the cache and 823 with the cache removed for `loop_engine_session_limit_waits_then_starts`. The value is the same, but the subprocess count and timing change on Linux and Windows. The handoff row says no change, while its change note says the spawn count falls on all systems.
- Reproduce: in a copy, put a wrapper `git` first on `PATH` that logs each `hash-object` call, then run `cargo test --locked --test cli loop_engine_session_limit_waits_then_starts`. With the cached code the log has 35 lines. With `root_hash` replaced by a direct `root_hash_uncached` call the log has 823 lines. Both runs pass on Linux.
- Expected: either gate the cache on `target_os = "macos"` so Linux and Windows keep the old code path, or the person changes the contract point to allow a same-value shared cache. The decision names which one.

### lead-4 (P3) Handoff README gate list omits the 1.89 test

- Kind: normal use
- Where: `handoff.md:43,50-53`, `README.md:788-797`
- Problem: The README Development block lists four gate commands, including `cargo +1.89 test --locked`. The handoff's "Done when: README gates on Linux" row and `Checks run` list only `cargo fmt`, `cargo clippy` and the default `cargo test`. I ran the missing gate: it passes, so the claim is true but the evidence list is incomplete.
- Reproduce: read `README.md:788-797` and `handoff.md:50-53`; run `cargo +1.89 test --locked --quiet` in `/config/workspace/Billet-b204`: exit 0, same counts as the default run.
- Expected: the handoff lists all 4 README gates, or says which was not run. No code change is needed.

## Verified claims

- Code state and diff: `Code:` matches the handoff. `git diff c80d774` in `/config/workspace/Billet-b204` touches only `src/hold.rs`, `src/loop/session_state.rs` and `tests/cli.rs`; no untracked work files; `git diff --check` exit 0; no code comments added. The diff base is `c80d774`; `main` is now `5981314` ("Let the navigator run accept when the work contract allows it") and touches `loop/*`, `src/loop/text.rs`, snapshots and two lines of `tests/cli.rs` at 51259 and 51405. The B204 tests diff is at 12888+, 13103+ and 60797+, so no hunk overlaps; the closer still rebases.
- Gates I ran in `/config/workspace/Billet-b204`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (unit 14, loop 74, cli 801 passed, 1 ignored, prompts 23); `cargo +1.89 test --locked --quiet` exit 0 (same counts); `cargo run --locked --quiet -- check` exit 0 (`registry is clean`); `cargo check --locked --tests --target x86_64-pc-windows-msvc` exit 0. The handoff did not list the 1.89 run; see lead-4.
- Handoff mac log: `/config/workspace/Billet/tmp/remote/billet-mac-20261218-212158.log` has header `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`, exit 0; cli `764 passed; 0 failed; 1 ignored`, prompts `23 passed`, unit `14`, loop `75`. Original failure log `201513.log` has `code: c80d774 only`, `746 passed; 18 failed; 1 ignored`; its 18 test names match the issue. I did not rerun the mac suite (no request to send the repository to billet-mac); the claim rests on the log. The worktree-changes run does not meet lead-1.
- Root cause and cache: probe in a copy counted `git hash-object` calls for `loop_engine_session_limit_waits_then_starts` with a logging `git` wrapper: 35 with the cache, 823 with a cache-drop mutant (matches the handoff claim that the cache cuts the spawn count; different count method). Mutant M2 (drop the cache) still passes Linux `loop_engine_session_limit_waits_then_starts` and `loop_engine_gate_counts_round_once_at_limit`; see Not verified for mac. A wrapper that adds 9 ms to each `hash-object` made both fixed and M2 pass on Linux in 5.60 s and 7.67 s, so Linux cannot reproduce the mac failure by this delay alone.
- Same hash value: mutant M1 (return the fixed value `0000000000000000` from `root_hash_uncached`) fails `loop_report_counts_a_round_whose_only_session_still_runs` at `tests/cli.rs:37602`; the unmodified test passes.
- Mac process helper: the final mac log has `loop_engine_session_wait_takes_the_stop_block_that_is_being_written` and the engine tests passing. Earlier mac logs show that test failed at 204012 before the sysctl helper and passed alone at 204836 after it. The final full log also includes the polling edits. I did not run mac tests myself.
- Test scaling and polling: `scaled_test_env` returns its input unchanged when `target_os` is not macOS (`tests/cli.rs:12888-12916`, code read), and the Linux full suite passes unchanged counts. The final mac log passes the session-limit and peak-hour tests. Two earlier full mac logs after the first scaling edits, 210135 and 211417, failed one test each (`above_one` and `usage_mark`); the final log 212158 includes the polling edits and passed once. Single-run stability is in Not verified.
- Mutants (copy `/config/workspace/Billet/tmp/b204-audit/repo`, removed at the end; each ran the tests for its point):
  - CP "root_hash returns the same hash value": M1 (fixed constant hash) caught by `loop_report_counts_a_round_whose_only_session_still_runs`.
  - CP "root_hash cache cuts git spawns on macOS": M2 (drop cache) not caught on Linux; probe count 823 vs 35; the mac suite was not run on M2 (Not verified).
  - CP "macOS pid_running ignores zombies": M3 (remove the mac block) cannot run on Linux; no repo test covers it; finding lead-2.
  - CP "macOS test waits and process helpers": no Linux mutant possible because the behavior is `cfg(target_os = "macos")`; the mac logs above are the evidence, not run by me.
  - CP "no change on Linux and Windows": scope point, checked by diff and the Linux/Windows gates, and probe M2 shows the shared cache effect (lead-3). No mutant for docs/gates/README text; no mutant for CLEAN=1 (gate, not product behavior).
- First-round cases:
  - files: `checked by a probe` — Rust probe against the built library: `pid_running` true for the live self process; false for a zombie child, reaped child, empty bytes, bad text and missing pid `999999999` on Linux. `root_hash` returns None on canonical/command/spawn error and caches only a successful hash (code read at `session_state.rs:159-200`); the change writes no files.
  - a tool or command failing in the middle of a change: `not used here, because` the change writes no files or persistent state; only the in-memory cache is added, a failed `git` call returns None and is not cached (code read at `session_state.rs:159-200`), and existing git-failure tests run in the full suite.
  - parallel work: `checked by a probe` — `git log main` showed `5981314` added after the base; its changed files and hunk lines do not overlap the B204 diff (see above). The audit copy is under `tmp/`, not the worktree; only this lead report is in progress (no other auditor report).
  - repository: `not used here, because` the change does not touch submodule, nested-checkout, rename or history code, and `root_hash` hashes the same canonical path bytes as before; the full suite passes the existing repository tests.
  - the system: `checked by a probe` — Linux full suite and gates pass; `cargo check --tests --target x86_64-pc-windows-msvc` passes; mac log read (not rerun by me). Another git version, long paths and a case-insensitive file system: `not used here, because` the change adds no git-version, path-length or case-fold logic and the cache key is the same canonical path as before.
  - a run started again or stopped in the middle: `checked by a probe` — full Linux suite passes `loop_engine_session_wait_takes_the_stop_block_that_is_being_written`, `loop_cruise_peak_hours_table_shows_no_wait_time_after_the_peak` and related kill/restart tests; the mac final log passes them too. The cache is per process and stored only in memory, so a restart makes one `git hash-object` call with the same value.

## Not verified

- Mac suite and `CLEAN=1`: not rerun here (the repository is not sent off this machine without a request). The log 212158 covers worktree changes, and a `CLEAN=1` run would copy only `c80d774` without the fix. Confirm with a commit and `CLEAN=1` run, or a person decision (lead-1).
- Mac stability: only one full mac run after the final polling edits (212158). Earlier full logs 210135 and 211417 each failed one of the same two tests before those edits. A second full mac run, or repeated `loop_engine_session_limit` runs, would confirm the flakiness is gone.
- Mac zombie behavior: not probed on billet-mac; the handoff says the same. A mac probe or test that spawns a zombie and calls `pid_running` would confirm it (lead-2).
- Whether the mac suite catches M2 (cache dropped) or a scaling-removal mutant: not run on mac. A targeted mac run of `loop_engine_gate_counts_round_once_at_limit` and the session-limit tests with the mutant would confirm.
- Windows runtime tests, other git versions, long paths and case-insensitive file systems: not run; only the Windows compile check and Linux full suite were run here.
