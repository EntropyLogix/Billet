# Audit: B186, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD `59357a9e4261248d96deb0eb3673b006910871fa`, diff `e80e3f7674ff`, untracked `441e26ddc6de`). Worktree: `/config/workspace/Billet-b186`. No other auditor reports in this round; this is the only report.

## Findings

### lead-1 (P2) An issue waiting for peak hours takes a parallel place

- Kind: normal use
- Where: `src/loop/engine/driver.rs:315-331` (`issue_active_place`), `src/loop/engine/driver.rs:189-224` (`tick_cruise`), `loop/README.md:683-684`
- Problem: after an issue started any role, `started` is `1`; `issue_active_place` returns true even when `waiting-peak` is set. Cruise counts the waiting issue as an active place, so with `--parallel N` it takes one place until the peak ends. The README says an issue waiting for peak hours takes no place. The handoff Summary also says the issue stays out of a parallel place.
- Reproduce: in a copy of the worktree, profile with `dev` and `lead` without `peak_hours`, and `closer` `claude` with `peak_hours` `mon-fri 01:00-04:00`; fixed clock `2026-12-21T01:30:00Z`; two prepared issues B1 and B2; run `blt-loop navigate cruise --parallel 1 B1 B2`. B1 runs `dev` and `lead`, then prints `Step: closer B1, agent claude, round 01, waits until 2026-12-21 04:00 UTC`. B2 stays `waits for a free place`; the `cruise-calls` file has only `dev claude B1` and `lead claude B1`.
- Expected: B2 starts its `dev` role and gets to its own peak wait while B1 waits for the closer peak; an issue waiting for peak hours takes no parallel place. Add a test with two issues, `--parallel 1` and a fixed clock.

### lead-2 (P2) Waiting for peak at the close step holds the close lock

- Kind: normal use
- Where: `src/loop/engine/driver.rs:1219-1254` (`decide_and_act` close step), `src/loop/engine/driver.rs:1440-1479` (`start_named_role` early return), `src/loop/close_lock.rs:105-124` (`record_free`)
- Problem: the close step calls `close_lock::acquire_run` before `start_named_role`. When `start_named_role` returns early to wait for a closer peak, the close lock stays recorded for the issue and the running driver pid. Other issues at the close step see the lock as busy and print `waits for the close of <issue>`, although no closer session runs.
- Reproduce: in a copy, `closer` list is `[{claude, no peak_hours}, {codex, peak_hours mon-fri 01:00-04:00}]`, `dev` has no `peak_hours`; fixed clock `2026-12-21T01:30:00Z`; two prepared issues B1 and B2; `blt-loop navigate cruise --parallel 2 B1 B2`; make `closer:claude` hit a usage limit once for the first issue. B1 starts `closer` with `claude`, hits the usage limit, then prints `Step: closer B1, agent codex, round 01, waits until 2026-12-21 04:00 UTC`. B2 reaches close and prints `Step: closer B2, agent claude, round 01, waits for the close of B1`; its free `claude` closer never starts (`cruise-calls` has only `closer claude B1`).
- Expected: waiting for peak at the close step does not take the close lock; B2 starts its `claude` closer and closes while B1 waits until 04:00, and B1 prints its peak wait line. Add a test for two issues with a closer list and a peak wait at close.

### lead-3 (P3) No test checks that peak hours change cruise only

- Kind: normal use
- Where: `src/loop/engine/driver.rs:1440`; `tests/cli.rs:13728-13919`; handoff Evidence line 45
- Problem: the handoff says "Work mode ignores peak hours ... Not separately tested in CLI", and the README says "Peak hours change cruise only" (`loop/README.md:717`). The code checks `self.mode == Mode::Cruise`, but no test runs `work` with `peak_hours`. Mutant M7 changes the condition to `if !self.allow_peak {` so work mode also enforces peak hours; all tests pass (full suite with the unrelated flaky test skipped, see Not verified). A probe of the real code shows work mode does ignore the peak: at fixed clock `2026-12-21T02:00:00Z` with `dev` peak `mon-fri 01:00-04:00`, `work B1` runs dev, lead and closer and closes with `Next: none`.
- Reproduce: in a copy of the worktree, replace `if self.mode == Mode::Cruise && !self.allow_peak {` at `src/loop/engine/driver.rs:1440` with `if !self.allow_peak {`; run `cargo test --locked --quiet -- --skip loop_engine_answer_reads_issue_again_under_lock`: 741 passed, 1 ignored in the CLI suite and 23 passed in `loop_prompts`.
- Expected: a test with a fixed clock inside a peak and a `peak_hours` entry on `dev`: `work ID` starts `dev` without a wait line and closes; it fails with mutant M7.

### lead-4 (P3) No test passes `--allow-peak` to a running run

- Kind: normal use
- Where: `src/loop/cruise.rs:411-415` (`any_option`); `tests/cli.rs:57013-57061`; handoff Evidence line 42
- Problem: the README says `--allow-peak` on a running run is refused (`loop/README.md:675-677`), and the handoff says `loop_engine_cruise_add_options_and_ended_read` asserts that refusal. That test passes `--parallel 2`, not `--allow-peak`, and checks only the shared refusal text (`tests/cli.rs:57028-57032`); no test passes `--allow-peak` while a run is running. Mutant M8 removes `|| options.allow_peak` from `any_option`: all tests pass (full suite with the unrelated flaky test skipped). With M8, `blt-loop navigate cruise --allow-peak` during a running run is treated as an ordinary wait call instead of being refused. The current code does refuse it.
- Reproduce: in a copy, remove `|| options.allow_peak` from the `any_option` expression at `src/loop/cruise.rs:411-414`; run `cargo test --locked --quiet -- --skip loop_engine_answer_reads_issue_again_under_lock`: 741 passed, 1 ignored in the CLI suite and 23 passed in `loop_prompts`.
- Expected: a test starts a cruise run with `CRUISE_SLEEP`, then runs `navigate cruise --allow-peak` and asserts the refusal names `--allow-peak` and adds nothing; it fails with mutant M8.

## Verified claims

- Gates in `/config/workspace/Billet-b186`, default `TMPDIR`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 on rerun (14, 0, 68, 743 with 742 passed and 1 ignored, 23, 0, 0); `cargo +1.89 test --locked --quiet` exit 0 with the same counts. The first `cargo test` run failed one unrelated test; see Not verified.
- Profile entry accepts `peak_hours` with days and UTC ranges and refuses bad values: unit tests `peak::tests::json_validation_accepts_and_refuses_peak_hours`, `peak::tests::invalid_peak_blocks_report_all_problems` and `config::tests::peak_hours_are_a_profile_entry_key` pass; the CLI assertion in `loop_cruise_peak_hours_choose_the_agent_at_a_fixed_clock` that `config --show` shows `dev        claude, m1, low, peak hours mon-fri 01:00-04:00,06:00-10:00 UTC` passes. Probe: a loop file with `days: "funday"` makes `config --show` print `Problems: - supervisor.profiles.one.dev[0].peak_hours[0].days: unknown day "funday"; use mon, tue, wed, thu, fri, sat or sun` and shows no profile.
- Matching days and UTC ranges: mutant M1 (`minute < end` changed to `minute <= end` in `Peak::active_at`, `src/loop/peak.rs:158`) is caught by `peak_checks_days_and_utc_ranges` (`assertion failed: !value.in_peak(at("2026-12-21T04:00:00Z"))`).
- Start before, in and after peak; next agent used in peak: test `loop_cruise_peak_hours_choose_the_agent_at_a_fixed_clock` passes; its assertions check `claude` at `2026-12-21T00:59:00Z`, `codex` at `01:00:00Z`, `claude` at `04:00:00Z`, no started line for the other agent, the closer closed and `Next: none`. Mutant M2 (the `find` accepts the in-peak entry) is caught by this test at "Peak in" (claude starts instead of codex).
- Wait when no agent is free; one line with agent and time: test `loop_cruise_peak_hours_wait_until_a_peak_ends` passes; its assertions check the wait line `Step: dev B1, agent claude, round 01, waits until 2026-12-21 04:00 UTC`, the table row `waits until 2026-12-21 04:00 UTC (claude)`, no started line, no agent call, no second wait line on another `navigate cruise`, and after restart at 04:00 the dev handoff, closer close and no wait line. Mutant M3 (`Peak::peak_end` returns `None`, `src/loop/peak.rs:169`) is caught: claude starts and closes instead of waiting. Mutant M4 (the `waiting-peak` marker check replaced by `if true`, `src/loop/engine/driver.rs:1464`) is caught: `wait line printed twice` with eight wait lines in the second output.
- Switch for one run (`--allow-peak`): test `loop_cruise_peak_hours_allow_peak_switch` passes; it runs `navigate cruise ID --allow-peak` at fixed clock `2026-12-21T02:00:00Z`, checks the dev handoff, no `waits until`, closer closed and `Next: none`. Mutant M5 (drop `&& !self.allow_peak` at `src/loop/engine/driver.rs:1440`) is caught: the test waits at 02:00 and fails the handoff assertion. The refusal of `--allow-peak` on a running run is in the code (`src/loop/cruise.rs:411-415`); its missing test is lead-4.
- Role started before peak goes on: test `loop_cruise_peak_hours_keep_a_role_that_started_before_the_peak` passes; it starts dev at `00:59`, kills the driver while dev sleeps, restarts at `01:30`, checks dev's handoff, no second dev start, closer close, `Next: none`, and one `dev claude B1` call. Mutant M6 (`issue_has_running` returns false, `src/loop/engine/driver.rs:298-303`) is caught by this test (duplicate starts and a failed stop).
- Work mode ignores peak hours: probe in a copy (profile dev peak `mon-fri 01:00-04:00`, fixed clock `2026-12-21T02:00:00Z`, `work B1`) runs dev, lead and closer and closes with `Next: none`. Mutant M7 is not caught: lead-3.
- README `## Navigator` and navigator role text: read `loop/README.md:665-717`, `loop/roles/navigator.md:116-152`, `loop/roles/config.md:48-61` and `loop/roles/config.md:109-115`; they describe the profile key, next agent, wait line, switch and cruise-only behavior in Basic English. Snapshot tests in `loop_prompts` pass (23 tests). Text/config point: no mutant.
- Contract notes: handoff `## Contract notes` is empty; `blt show B186` has no contract note IDs.
- Mutants (all in a copy at `/tmp/opencode/b186-audit/mutants` with its own target, sources restored after each; scratch removed at the end): M1 caught, M2 caught, M3 caught, M4 caught, M5 caught, M6 caught, M7 not caught (lead-3), M8 not caught (lead-4). Points without mutants: profile validation and documentation are configuration/text points; the running-run refusal is covered by M8; `--allow-peak` parsing/usage is text/config plus the switch test M5.
- First-round cases:
  - files (missing, unreadable, not made by the tool, empty): checked by probes and unit tests: an invalid `peak_hours` loop file reports one problem and adopts no profile; an empty `peak_hours` list and a bad time range are refused by `json_validation_accepts_and_refuses_peak_hours`; the wait marker is written by the tool's `progress_set` (tmp file plus rename). A missing or empty roles table takes the existing `settings.is_empty()` failed stop path (read in `src/loop/engine/driver.rs:1425-1438`); no user-made file is read by peak code.
  - a tool or command failing in the middle of a change (all or nothing): not used here, because the peak path writes only the single existing `waiting-peak` progress line (tmp plus rename) and returns before preparing or launching a role; it adds no multi-file change, and a failed write returns the error as before.
  - parallel work (other loops, other issues changing main): checked by probes with two issues and `--parallel`: lead-1 (waiting issue takes a place) and lead-2 (waiting closer holds the close lock). Other loops and main are not touched by the new code; state and clock are per issue/process.
  - repository (submodules, nested checkouts, renames, long histories): not used here, because no git history, refs or path logic changed; peak code reads only the existing roles table and time.
  - system (another OS, another git version, long paths, a file system that ignores letter case): not used here, because the new code is pure integer/string UTC parsing with no path, git or case logic; the peak CLI tests are `#[cfg(unix)]` and no Windows run was made.
  - a run started again or stopped in the middle: checked by the two restart tests above and a probe: `navigate cruise stop B1` while B1 waits for peak prints `Stopped: B1 (dev, round 00, not running)`, clears `waiting-peak`, ends the run with `Run ended: 1 issue: 0 closed, 1 stopped` and `Next: none`.

## Not verified

- The first full `cargo test --locked --quiet` run in the worktree failed `loop_engine_answer_reads_issue_again_under_lock` at `tests/cli.rs:61019`; `session wait` printed the old `Stop: B1 round 00: auditors` block and `Next: blt-loop session wait B1` instead of `Next: none`. The test passed alone five times and passed on a second full run; it also passed in `cargo +1.89 test --locked --quiet`. It uses work mode without `peak_hours`; the diff only adds peak tests elsewhere in `tests/cli.rs`. It looks like an existing load/race flake; running that test many times under load on `main` would confirm. Mutant M7 and M8 full runs skipped this test to avoid the unrelated failure.
- Windows and other operating systems were not run; the shim peak tests are Unix-only. The new peak and clock code has no OS-specific calls.
- A real wall-clock run crossing a peak boundary was not done; tests use the fixed clock and restart the driver at the next clock. `Peak::peak_end` unit assertions cover the minute boundary.
