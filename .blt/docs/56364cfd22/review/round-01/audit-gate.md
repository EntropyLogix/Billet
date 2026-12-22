# Audit: B272, round 01 (gate)

## Verdict

changes needed

## Code state

`/config/workspace/Billet-b272` on branch `b272-let-cruise-wait-in-the-background-until-there-is-a-reason-to-return` matches the handoff (`HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff 7d51f07e7a63 untracked e69de29bb2d1`), checked with `blt-loop audit B272 --gate` and `blt-loop status B272`.

No `decision.md` is written by the gate auditor because `gate-2` and `gate-3` need a contract decision; the lead takes the round.

## Findings

### gate-1 (P1) Early offset write in wait_cruise loses steps on wake and loses stops when output fails

- Kind: normal use
- Where: `src/loop/cruise.rs:461-500`, `src/loop/cruise.rs:528-538`, `src/loop/cruise.rs:598-608`, `src/loop/cruise.rs:621-632`
- Problem: Case group: `wait_cruise` calls `engine::consume_in_run` inside its loop and writes `events.offset` to disk before it knows that this waiter will print those events, and before `stdout.write_all` and `stdout.flush` succeed (unlike `finish_cruise_end` at `src/loop/engine.rs:1844-1846` and `channel::with_unread` at `src/loop/navigate/channel.rs:408-413`).
  1. Two `--wait` processes run at the same time when a reason arrives (`usage limit`, `stop`, `waits until`, or `closed`). Waiter 1 takes the reason line. Waiter 2 then runs `consume_in_run`, takes later non-reason steps (`Step: dev ..., handoff written`) into `seen` and moves `events.offset` on disk, loops at `src/loop/cruise.rs:495` because `return_reasons(&seen, ...)` is empty, and later exits at `wake_return` (`src/loop/cruise.rs:466`), which drops `seen`. Those steps never print anywhere.
  2. A `cruise --wait` (or `cruise`) process hits a broken `stdout` pipe or dies between `consume_in_run` (`src/loop/cruise.rs:475`) and `stdout.flush()` (`src/loop/cruise.rs:604`). `events.offset` is already past the `Stop:` block and `stop_block_announced` stays true, so the next `cruise --wait` never returns for that stop (it sleeps to `--wake` and prints `Nothing needs an answer`, or hangs forever with `--wake off`), and `cruise` without `--wait` never prints the `Stop:` block again.
- Reproduce: (1) Start a run where `dev` has `[claude, codex]`, `claude` hits a usage limit, `codex` writes a handoff, and `lead` sleeps 6s. Run waiter 1 (`cruise --wait --wake off` with `BLT_LOOP_TEST_END_GATE`) and waiter 2 (`cruise --wait --wake 5` with `BLT_LOOP_TEST_END_GATE` and `BLT_LOOP_TEST_WAKE_SECONDS=4`) until both peek `usage limit`; open waiter 1's gate so it takes `usage limit`; wait until `handoff written` is in `cruise/events`; open waiter 2's gate and let it hit wake; then run waiter 3 (`cruise --wait --wake off`) to the end. `handoff written` appears `0` times across all three outputs. (2) Add an issue with no preparation note, spawn `blt-loop navigate cruise B1 --wait` with `stdout` closed so it exits with code `2`, then run `blt-loop navigate cruise --wait` with `BLT_LOOP_TEST_WAKE_SECONDS=1`: it prints `Reason: wake. Nothing needs an answer. Next: run blt-loop navigate cruise --wait --wake 50 again`.
- Expected: `events.offset` and `stop-shown` move forward only for events that were written and flushed to `stdout`. A waiter that keeps waiting or returns a wake line takes no event on disk, and a failed `stdout` write loses no stop or step.

### gate-2 (P1) Four --wait exit paths lack a Reason first line, and wake with a prefix prints five lines with Next first

- Kind: normal use
- Where: `src/loop/cruise.rs:451-570`, `src/loop/cruise.rs:621-632`, `src/loop/cruise.rs:679-716`, `src/loop/cruise.rs:1512-1514`, `src/loop/cruise.rs:1691-1701`, `src/loop/cruise.rs:1713-1715`, `src/loop/cruise.rs:1785-1799`, `src/loop/cruise.rs:1966-1974`, `src/loop/cruise.rs:2094-2096`
- Problem: Case group: returns of `navigate cruise --wait` outside the main tail of `wait_cruise` break `"The first line of each return names its reason"` or `"After MINUTES since the wait started, it returns with one line"`.
  1. `ended_run_read` (`src/loop/cruise.rs:1691-1701`): when the driver writes `cruise/end` before `blt-loop navigate cruise --wait` starts, stdout begins with `Step: ...` (or `Run ended:` or `Next: none`) and has no `Reason:` line.
  2. `engine::print_run_gone` (`src/loop/cruise.rs:451,475,506,515,530,541,568,1512,1713,2094`): when two `cruise --wait` commands run at the end of a run, the second waiter prints `Next: none\n` (plus any `prefix` or `seen`) with no `Reason:` line.
  3. `to_add.is_empty()` (`src/loop/cruise.rs:1785-1799`) and `old_end.taken` (`src/loop/cruise.rs:1966-1974`): `blt-loop navigate cruise B1 --wait` when `B1` is already closed prints `Closed, not added: B1\nNext: none\n` with no `Reason:` line; starting a new run `blt-loop navigate cruise B2 --wait` while an unread `cruise/end` exists prints the old run's `Step: ...` and `Next: none` before the new run's `Reason:` line.
  4. `wake_return` (`src/loop/cruise.rs:621-632`): when `prefix` is not empty (starting a run with `blt-loop navigate cruise B1 --wait --wake 7` or adding or changing an issue with `--wait`), a wake prints `Reason: wake. Nothing needs an answer. Next: run blt-loop navigate cruise --wait --wake 7 again` on line 1 followed by `Run: ...`, `Profile: ...`, `Stops: ...`, `Added: B1` on lines 2–5 (five lines instead of one, with `Next:` on line 1 instead of at the end). How a wake on a start or add call reconciles one line, `Reason:` on line 1, and not losing `Run: / Added: / Changed:` needs a contract decision.
- Reproduce: (1) Run `blt-loop navigate cruise B1` with `BLT_LOOP_WAIT=0`, wait until `cruise/end` exists, then run `blt-loop navigate cruise --wait`: line 1 is `Step: dev B1, ...` and `Reason:` is missing. (2) Run two `blt-loop navigate cruise --wait --wake off` commands until the run ends: one prints `Next: none\n`. (3) Close `B1` and run `blt-loop navigate cruise B1 --wait`: stdout is `Closed, not added: B1\nNext: none\n`. (4) Run `blt-loop navigate cruise B1 --wait --wake 7` with `BLT_LOOP_TEST_WAKE_SECONDS=1` while `dev` sleeps 4s: stdout has 5 lines with `Next:` on line 1.
- Expected: Every return of `blt-loop navigate cruise --wait` has `Reason: ...` as line 1, and the contract or lead decides how start, add, change, and already-closed headers interact with `--wake` and immediate returns.

### gate-3 (P1) An unanswered stop already in the run hangs --wake off and makes --wake say nothing needs an answer

- Kind: normal use
- Where: `src/loop/cruise.rs:439-467`, `src/loop/cruise.rs:621-632`
- Problem: Case group: inside its loop, `wait_cruise` checks only unread `paths.events` bytes (`has_stop_line(&all)`) and ignores active stops on queued issues (`settled_stop` / `active_stop`). When an issue already has an unanswered stop whose `Stop:` line was taken by an earlier call or by a concurrent waiter:
  1. `blt-loop navigate cruise --wait` sleeps until `--wake` and prints `Reason: wake. Nothing needs an answer. Next: run blt-loop navigate cruise --wait --wake 50 again`, although the stopped issue needs an answer.
  2. `blt-loop navigate cruise --wait --wake off` hangs forever when every remaining issue in the run is stopped (including the second waiter when two `cruise --wait --wake off` processes wait on a run that stops).
  Whether `--wait` returns at once with `Reason: stop` whenever any queued issue has an active stop, or waits while another `--parallel` issue still runs (and what `--wake` prints then), needs a contract decision.
- Reproduce: Add `B1` with no preparation note. Run `blt-loop navigate cruise B1 --wait` once (returns `Reason: stop`). Without answering `B1`, run `blt-loop navigate cruise --wait` with `BLT_LOOP_TEST_WAKE_SECONDS=1`: it prints `Reason: wake. Nothing needs an answer. Next: run blt-loop navigate cruise --wait --wake 50 again`. Run `blt-loop navigate cruise --wait --wake off`: it does not return.
- Expected: `--wake` never prints `Nothing needs an answer` while an issue in the run needs an answer at a stop, and `--wake off` never hangs when no issue in the run can move past an unanswered stop, per the contract decision on `--parallel` stops.

### gate-4 (P1) Concurrent channel readers make cruise --wait return Reason: message with no message, or print a message without message in Reason

- Kind: normal use
- Where: `src/loop/cruise.rs:444-449`, `src/loop/cruise.rs:495-499`, `src/loop/cruise.rs:551-554`, `src/loop/cruise.rs:598-608`, `src/loop/cruise.rs:634-675`
- Problem: Case group: `wait_cruise` peeks `channel::has_unread` without a lock in the polling loop (`src/loop/cruise.rs:447`), formats `Reason:` from `message_seen` (`src/loop/cruise.rs:552`), and only locks and drains the channel later in `emit_cruise_with_shared` (`src/loop/cruise.rs:651`).
  1. When two `blt-loop navigate cruise --wait --wake off` processes (or `cruise --wait` and `blt-loop navigate inbox --wait`) run at the same time and one foreign message arrives, both see `has_unread == true` and break out of the loop; one drains and prints the message, while the other returns early with `Reason: message` and no message at all.
  2. When `wait_cruise` exits the loop for another reason with `message_seen == false` and a foreign message arrives before `emit_cruise_with_shared`, `emit_cruise_with_shared` drains and prints `--- shared messages ---` without `message` in `Reason:`.
- Reproduce: Set up shared notes and `talk free` between two projects, start a cruise run with `dev` sleeping 15s, spawn two `blt-loop navigate cruise --wait --wake off` processes, and run `blt-loop navigate say "only-one-msg"` in the other project. Both exit: one prints the message; the other prints `Reason: message` followed only by `Issues:` and `Next:`.
- Expected: `--wait` returns for `message` only when this process actually consumes unread foreign messages (or a channel error), going on waiting if another reader took the message and no other reason holds; and `Reason:` names `message` whenever unread messages are printed in that return.

### gate-5 (P1) wait_cruise does not restart a dead background driver during a long --wait

- Kind: forced failure
- Where: `src/loop/cruise.rs:439-501`
- Problem: Unlike `wait_cruise_issue` (`src/loop/engine.rs:2616-2631`), `wait_cruise` runs `ensure_cruise_driver` only before entering its wait loop (`src/loop/cruise.rs:1512, 1712, 2093`). With `--wait` (and `--wake off`), there is no 9-minute return to start a dead `_engine cruise` driver again; if the driver dies mid-run, the run stalls for 50 minutes until `--wake` or forever with `--wake off`.
- Reproduce: Start a cruise run, attach `blt-loop navigate cruise --wait` with `BLT_LOOP_TEST_WAKE_SECONDS=3`, send `SIGKILL` to the PID in `cruise/driver.pid` after 0.2s, and wait: no new driver starts during the wait and the command returns `Reason: wake...` (or hangs with `--wake off`).
- Expected: While waiting, `wait_cruise` checks that the driver is still alive when `paths.end` is absent and starts it again with `ensure_cruise_driver`, as `wait_cruise_issue` does.

### gate-6 (P2) Three behavior mutants survive the new cruise wait tests

- Kind: normal use
- Where: `tests/cli.rs:83288-83305`, `tests/cli.rs:83384-83428`, `tests/cli.rs:83509-83548`, `src/loop/cruise.rs:44-52`, `src/loop/cruise.rs:463-497`
- Problem: Case group: three behavior contract points lack isolated test assertions, so breaking them in `src/loop/cruise.rs` passes all `loop_cruise_*` tests.
  1. Return for a closed issue while the run goes on (`Done when: tests show a return for each reason`): `loop_cruise_wait_returns_when_the_issue_closes_and_the_run_ends` runs one issue, so closing it also ends the run (`paths.end.is_file()`). Ignoring `engine::closed_ids` when `mode.is_some()` survives every test. There is also no test for `Reason: end` without `closed` (for example after `navigate cruise stop`).
  2. `--wake MINUTES` scaling (`Done when: tests cover --wake with a number`): every `--wake` test sets `BLT_LOOP_TEST_WAKE_SECONDS`, bypassing `minutes.saturating_mul(60)` in `wake_duration` (`src/loop/cruise.rs:44-51`). Changing `minutes.saturating_mul(60)` to `minutes` survives every test.
  3. Second waiter keeping its wait when another waiter takes a mid-run reason (`Done when: two waits at the same time lose no event`): `loop_cruise_two_waits_at_the_same_time_lose_no_event` checks only run end on one issue and does not check each waiter's `Reason:` line. Removing `if mode.is_some() && return_reasons(&seen, has_msg, false).is_empty() { continue; }` (`src/loop/cruise.rs:495`) survives the test.
- Reproduce: In a temporary copy of the repository, apply each of the three changes in `src/loop/cruise.rs` one at a time and run `cargo test --locked --test cli loop_cruise_`: all tests pass.
- Expected: Tests catch all three mutants: (1) a two-issue run where `--wait` returns `Reason: closed` when the first issue closes while the second still runs, plus an `end`-only return; (2) a test that exercises `minutes.saturating_mul(60)` without `BLT_LOOP_TEST_WAKE_SECONDS`; (3) two `--wait` processes across a mid-run reason where one returns that reason, the other keeps waiting until a later reason, and both have valid `Reason:` first lines.

## Verified claims

- Handoff tests and assertions: read `tests/cli.rs:83246-83548` and the 4 updated usage tests (`tests/cli.rs:32645, 55390, 69458, 76391`), and ran `cargo test --locked --test cli loop_cruise_` (134 passed), the 4 usage tests, and `cargo test --locked --test loop_prompts` (23 passed).
- README gates and guidelines: `cargo fmt --all -- --check` passed; `cargo clippy --locked --all-targets -- -D warnings` passed; full `cargo test --locked` ran (14 + 99 + 983 + 23 passed; `loop_cruise_retries_other_roles_over_own_in_progress_reports` failed once under parallel build load and passed in 4.1s on rerun and in the 134-test `loop_cruise_` run); `cargo +1.89 check --locked --all-targets` and `cargo +1.89 test --locked` on lib, bins, `loop_prompts`, and the new cruise wait tests passed. Checked `AGENTS.md`: no code comments in the Rust diff; agent-facing text in `loop/roles/navigator.md`, `src/loop/cruise.rs`, `src/loop/help.rs`, and `src/loop/text.rs` is in Basic English.
- Navigator note 1 (`loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`): passed in our full `cargo test --locked` run. Read `tests/cli.rs:81889-82360` and `src/loop/navigate/channel.rs`: that test never calls `navigate cruise` and shares no changed code with B272; its load sensitivity comes from fixed `150ms` and `500ms` sleeps in its `inbox --wait` vs `inbox` startup race (`tests/cli.rs:82203-82277`).
- First-round probes:
  - files (missing, unreadable, not made by the tool, empty): checked by a probe (`cruise/events.offset` overwritten with `corrupted\nnot-a-number\n` during `cruise --wait` recovered and returned all events with exit code 0; missing `events` and `channel.jsonl` treated as empty; malformed `channel.jsonl` returns `Reason: message` and prints the channel repair message).
  - a tool or command failing in the middle of a change (all or nothing): checked by a probe (closed `stdout` pipe during `cruise --wait` return exposed `gate-1`; `SIGKILL` of `cruise/driver.pid` during `cruise --wait` exposed `gate-5`; refused `--wake` and `--wait` flags wrote no `cruise/settings`).
  - parallel work (other loops, other issues changing main): checked by a probe (two concurrent `cruise --wait` processes on usage limit + wake exposed `gate-1`, at run end exposed `gate-2`, on stop exposed `gate-3`, and on channel message exposed `gate-4`).
  - the repository (submodules, nested checkouts, renames, long histories): checked by a probe (`blt-loop navigate cruise` and `blt-loop navigate cruise --wait --wake off` run from a linked git worktree shared the main checkout's cruise state and closed the issue with exit code 0; submodules, renames, and long histories are not used by `cruise --wait` or `--wake`).
  - the system (another OS, another git version, long paths, a file system that ignores letter case): checked by a probe (`BLT_LOOP_WAIT` vs `--wake`, case-sensitive `--wake OFF` refusal, `u64::MAX / 60` bound, overflow-safe `started.elapsed() >= after`, and Windows code inspection of `src/loop/cruise.rs`, `src/loop/issue.rs:408-425`, `src/loop/text.rs:195-201`, and `src/loop/navigate/channel.rs`).
  - a run started again or stopped in the middle: checked by a probe (`blt-loop navigate cruise stop` while `cruise --wait --wake off` waited returned `Reason: end` and `Run ended: 1 issue: 0 closed, 1 stopped`; `cruise --wait` after a run already ended and `cruise B2 --wait` replacing an unread ended run exposed `gate-2`).
- Mutants (tested in an isolated temporary copy):
  - Return for a stop (`is_stop = mode.is_none() && has_stop_line(&all)`): caught by `loop_cruise_wait_returns_for_a_stop_and_prints_other_steps_in_order`.
  - Return for a closed issue while run goes on (ignore `engine::closed_ids` when `mode.is_some()`): survived (`gate-6`).
  - Return for the end of the run (`mode.is_none() && paths.end.is_file()`): caught by `loop_cruise_wait_returns_when_the_issue_closes_and_the_run_ends`.
  - Return for a usage limit (`has_usage_limit_line` -> `false`): caught by `loop_cruise_wait_returns_for_a_usage_limit`.
  - Return for a wait for a reset or peak hours (`has_reset_wait_line` -> `false`): caught by `loop_cruise_wait_returns_when_a_role_waits_for_the_end_of_peak_hours`.
  - Return for a channel message (`has_msg` gated by `mode.is_none()`): caught by `loop_cruise_wait_returns_for_a_message_in_the_channel`.
  - Other steps do not end the wait (`has_usage_limit_line` matches `, handoff written`): caught by `loop_cruise_wake_returns_one_line_and_other_steps_come_once_at_the_next_return` and `loop_cruise_wait_returns_for_a_stop_and_prints_other_steps_in_order`.
  - `--wake MINUTES` scaling (`Duration::from_secs(minutes)`): survived (`gate-6`).
  - `--wake` default 50 (`DEFAULT_WAKE_MINUTES = 30`): caught by `loop_cruise_wake_defaults_to_fifty_minutes`.
  - `--wake off` never wakes for time (`Wake::Off` -> `Some(wake_duration(1))`): caught by `loop_cruise_wake_off_and_the_wait_variable_do_not_end_a_wait`.
  - `--wake` refused without `--wait` (disable `!options.wait` check): caught by `loop_cruise_refuses_a_bad_wake_and_wake_without_wait`.
  - First line names its reason (fixed `Reason: stop` in `wait_cruise`): caught by `loop_cruise_wait_returns_when_the_issue_closes_and_the_run_ends`.
  - `navigate cruise` without `--wait` keeps `BLT_LOOP_WAIT` (`timed_out = false`): caught by `loop_cruise_without_wait_keeps_the_wait_variable`.
  - `BLT_LOOP_WAIT` ignored with `--wait` (`timed_out = started.elapsed() >= timeout`): caught by `loop_cruise_wake_off_and_the_wait_variable_do_not_end_a_wait`.
  - Stolen reason waiter goes on waiting (drop empty-reason `continue` at `src/loop/cruise.rs:495`): survived (`gate-6`).
  - Points without mutants: `README.md`, `loop/README.md`, `loop/roles/navigator.md`, `src/loop/help.rs`, `src/loop/text.rs`, and `tests/snapshots/*` are text, documentation, and snapshot items, checked by reading and `tests/loop_prompts`.

## Not verified

- Running `--wait` and `--wake` on a Windows host (`tests/cli.rs` marks cruise tests `#[cfg(unix)]`; Windows code paths were checked by reading; running the new tests or probes on Windows would confirm live file-locking and process behavior there).
