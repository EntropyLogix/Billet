# Audit: B272, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B272`: `Code: matches the handoff (HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff 7b5e31da6f64 untracked e69de29bb2d1)`. I read the diff against `ea660dd` (the merge base with `main`) in `/config/workspace/Billet-b272`. All probes and mutants ran in a copy in `/tmp/b272-lead-BLYO` (deleted at the end).

## Findings

### lead-1 (P1) A `--wait` return whose stdout is not read stops the whole run

- Kind: rare system
- Where: `src/loop/engine.rs` `print_peeked_in_run` (calls `write_cruise_end_output` while it holds the `lock_run` guard and `paths.events_guard`), called by `src/loop/cruise.rs` `wait_return`. The engine adds events with `append_events`, which takes the same `events_guard` (`src/loop/engine.rs:1632-1643`).
- Problem: the write to `stdout` blocks when the reader of the pipe is slow, stopped or gone without closing it, and the output is larger than the pipe buffer (64 KiB on Linux, less on macOS at first). While it blocks, the waiter holds `cruise.events.guard`, so the driver blocks on its next event and no issue of the run moves. Plain `navigate cruise` takes the events first and writes after it lets the lock go, so it does not stop the engine. This is the navigator's question (1) for this round. Cases of the group: (a) the engine blocks on `cruise.events.guard` (reproduced); (b) other commands that take the end lock (`lock_run`) while the waiter holds it (see "Not verified").
- Reproduce: probe test in the copy, with `held_run`: spawn `navigate cruise --wait --wake off` with `stdout` piped and not read; append about 214 KB of `Step:` lines and one usage limit line to the events file; after 4 s, `try_lock` on `cruise.events.guard`; open the gate and wait 40 s for the issue to close; then read the pipe. Output:
  - `--wait`: `events.guard held: true`, `closed within 40 s while pipe unread: false`, then after the pipe is read: `closed after drain: true in 407ms`.
  - plain `navigate cruise` (`BLT_LOOP_WAIT=3`), same steps: `events.guard held: false`, `closed within 40 s while pipe unread: true`.
- Expected: a waiter whose `stdout` is not read stops no engine step: the issues of the run go on and the events are written, as with plain cruise. D1 of round 01 still holds: a wait takes only what it printed, two waiters print each step once, a failed write loses no step and no stop. A test with a pipe that nobody reads and more output than the pipe holds shows the run goes on.

### lead-2 (P3) The wait loop starts `blt` about 2 times per issue per second for the whole wait

- Kind: normal use
- Where: `src/loop/cruise.rs` `wait_for_reason` (`round == 1 || round.is_multiple_of(10)` → `stopped_state` → `run_stops` and `engine::cruise_issues_remain`, each `blt show --json` per issue through `issue::load_at`).
- Problem: the check for an unanswered stop (D3 of round 01) runs about once a second also when no stop was ever printed. Each check starts one `blt` per issue in the queue, and again one per issue that is not stopped. For a 50 minute wait that is about 6000 processes per issue; with `--wake off`, with no end. Plain cruise starts none while it waits.
- Reproduce: probe test in the copy, with a `blt` wrapper first in `PATH` that writes one line for each call of the waiter only; `held_run` with one issue; 10 s of waiting. `--wait --wake off`: 22 calls. Plain `navigate cruise` with `BLT_LOOP_WAIT=30`: 2 calls.
- Expected: the wait does not start `blt` again and again when nothing can be stopped: for example the check runs only while a printed stop waits for an answer, or much less often. D3 tests still pass.

### lead-3 (P3) Line 1 of an end return names only `end` when the run ended before the wait

- Kind: normal use
- Where: `src/loop/cruise.rs` `ended_run_read` (`head` is a fixed `Reason: end\n`) and the old-end return in `attempt` (`Reason: end\n` before `batch.text`).
- Problem: `wait_end_return` builds line 1 with `return_reasons` from the printed events, so a run that ends during the wait prints `Reason: closed, end` (test `loop_cruise_wait_returns_when_the_issue_closes_and_the_run_ends`). When the same run ended before the wait started, the same events print with `Reason: end` only. The README says line 1 "names the reasons". A usage limit or a closed issue in that batch is then not named on line 1.
- Reproduce: probe test in the copy: `navigate cruise ID` with `CRUISE_SLEEP=dev:2`, `BLT_LOOP_WAIT=1`; wait for `cruise/end`; `navigate cruise --wait`. Output line 1 is `Reason: end`, and the output has `Step: closer B1, agent claude, round 01, closed`.
- Expected: for the same printed events, line 1 names the same reasons, whatever the timing: an end return names `closed`, `usage limit`, and the other reasons of its events, as `wait_end_return` does.

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --all -- --check`: 0. `cargo clippy --locked --all-targets -- -D warnings`: 0. `cargo test --locked`: 14, 101, 997 (1 ignored), 23 passed, 0 failed. Windows gate of the README (navigator question 2): `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: 0, no warnings.
- Round 01 decision, each item:
  - D1 take only what is printed: confirmed by reading `peek_batch_in_run` / `print_peeked_in_run` (offset moves after the write and flush, only when it did not move) and by the passing tests `..._union_of_two_waiters_...` and `..._with_a_closed_stdout_loses_no_stop`. `wake_return` and `wait_gone` take nothing. But the lock held during the write gives lead-1.
  - D2 line 1 `Reason:`: the 5 tests pass; read the code paths `ended_run_read`, closed ID (`ended_pending`), old end, `wait_gone`, `wake_return`. Line 1 is `Reason:` in all. See lead-3 for the list of reasons.
  - D3 unanswered stop: tests pass; mutant below. See lead-2 for its cost.
  - D4 message only when taken: read `emit_shared` (`head(!messages.is_empty())`; `None` gives `Moved` and the loop goes on); test passes.
  - D5 dead driver: `driver_alive_in_run` then `ensure_cruise_driver` in the loop; test passes.
  - D6: the 3 tests and 2 unit tests are there and pass (`cargo test` bins: 101 passed).
  - D7: `loop/README.md`, `loop/roles/navigator.md`, help and snapshots say what D2 and D3 decide; `loop_prompts` 23 passed. Basic English: checked, no finding.
- Contract notes: the header has no `Contract notes:` line; the handoff says none. No finding.
- Case group of D1 (later round, same path: every `--wait` return writes then takes): `wait_return` (lead-1), `wait_end_return` and `ended_run_read` (write under `finish_cruise_end`, at the end of the run; the engine has ended, so no step is blocked), `wake_return` and `wait_gone` (take nothing). A failed write: `?` returns before `write_offset`, checked by the developer's test and by reading.
- Mutants (in the copy, product code only):
  - D3, `if !stopped.is_empty() && !can_move` → `if !stopped.is_empty()`: `loop_cruise_wait_goes_on_while_another_issue_moves_and_the_wake_names_the_stopped_one` fails in 0.7 s. Caught.
  - Reasons, `|| has_reset_wait_line(events)` removed from `due`: `loop_cruise_wait_returns_when_a_role_waits_for_the_end_of_peak_hours` does not end in 600 s (it would end at the 50 minute wake with the wrong line 1). Caught, but only by a very slow test; no finding, as the default wake makes it fail.
  - Not made: D1, D4, D5, D6 (the developer's mutant table covers them, and my reading of the code agrees); text and documents (no mutant needed).
- Navigator question 3, size of the new code: about 420 lines of product code in `cruise.rs`, 67 in `engine.rs`, 760 of tests. What can go with no contract point lost: (a) `wait_end_return` repeats `ended_run_read` (take the end, print, `finish_cruise_end`); one function with `return_reasons` also fixes lead-3; (b) `twoway` is `engine::bytes_contain`; (c) in the `--wake` parse, `bad`, the `u64::MAX / 60` filter and `saturating_mul` check the same thing twice. Plain cruise keeps its own copy of the stop block loop, as the navigator asked. The tests overlap a little (`..._two_waits_at_the_same_time_lose_no_event` and the union test), but each checks a different decision item.

## Not verified

- lead-1 case (b): by reading, `lock_run` (the end lock) is also held during the write, and `in_run` takes it for `peek_in_run`, `consume_in_run`, `queue_in_run`. So plain `navigate cruise`, an add, or a second waiter would also wait while the pipe is not read. A probe that runs plain `navigate cruise` while the waiter is blocked would confirm it.
- Windows behavior of `--wait`: the cruise tests are `cfg(unix)`; only clippy for Windows ran.
