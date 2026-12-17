# Handoff: B190, round 12

## Summary

D1 done: two new tests put the last close line of the run between the peek and the take, in `navigate cruise` (`wait_cruise`) and in `session wait ID` (`wait_cruise_issue`). The window is certain: a test gate holds the driver before it writes that close line, and only the wait opens the gate, after its peek. No product behavior change without the test env.

## Changes

- `src/loop/engine.rs:826` `pause_before_take`: test hook. With `BLT_LOOP_TEST_CLOSE_GATE=DIR`, when `DIR/ready` is there and `DIR/open` is not, it writes `DIR/open`, then waits (at most 10 s) until the events file gets bigger. Without the env it returns at once.
- `src/loop/engine.rs:1313-1315` (`wait_cruise_issue`) and `src/loop/cruise.rs:280-282` (`wait_cruise`): call the hook between the peek and the take, only when there is no stop and no time out.
- `src/loop/engine/driver.rs:1760` `gate_close`, called at `:679` just before the close line is written: with `BLT_LOOP_TEST_CLOSE_GATE=DIR` and `BLT_LOOP_TEST_CLOSE_GATE_ID` equal to the issue, it writes `DIR/ready` and waits (at most 60 s) for `DIR/open`.
- `tests/cli.rs:13559-13645`: helpers `close_gate_setup`, `close_gate_env`, `wait_for_close_gate`, and the two tests below. Flow: `navigate cruise FIRST SECOND --parallel 1` with `BLT_LOOP_WAIT=1`, `CRUISE_SLEEP=dev:3`, `BLT_LOOP_TEST_CLOSE_PAUSE=1` and the gate on SECOND returns by time out before any close; the test reads no events until `DIR/ready` is there (FIRST closed, SECOND at its close); then one wait call peeks FIRST's close (not end due), opens the gate, and takes SECOND's close. `BLT_LOOP_TEST_CLOSE_PAUSE` keeps the end file away for 3 s after the take, so a wait without the `continue` cannot find the end by chance.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: `session wait ID` (ID closed earlier) takes the last close line after the peek: end lines and `Next: none` | `tests/cli.rs:13626` `loop_cruise_session_wait_that_takes_the_last_close_after_the_peek_prints_the_end`: `:13638` gate opened by this call; asserts SECOND's close, `Run ended: 2 issues: 2 closed, 0 stopped`, ends with `Next: none` (`:13644`). Pass. |
| D1: fails when the `continue` after the take in `wait_cruise_issue` is removed | Mutant `src/loop/engine.rs:1328` `continue;` → `{}`: 3 runs of `cargo test -q --test cli takes_the_last_close_after`, each `1 passed; 1 failed`; failing test named in a 4th run: `loop_cruise_session_wait_that_takes_the_last_close_after_the_peek_prints_the_end`. Source restored, then checked. |
| D1: `navigate cruise` takes the last close line after the peek: end lines and `Next: none` | `tests/cli.rs:13597` `loop_cruise_wait_that_takes_the_last_close_after_the_peek_prints_the_end`: `:13614` gate opened by this call; asserts both close lines, `Run ended: 2 issues: 2 closed, 0 stopped`, ends with `Next: none` (`:13621`). Pass. |
| D1: fails when the `continue` after the take in `wait_cruise` is removed | Mutant `src/loop/cruise.rs:292` `continue;` → `{}`: 3 runs, each `1 passed; 1 failed`; failing test in a 4th run: `loop_cruise_wait_that_takes_the_last_close_after_the_peek_prints_the_end`. Source restored, then checked. |
| D1: the four tests of round 11 still pass | Now at `tests/cli.rs:13436`, `:13463`, `:13507`, `:13529`; pass in the full suite below. |
| D1: full suite passes; no `_engine` process stays | `cargo test -q`: exit 0, all results ok (cli: 732 passed, 1 ignored). `pgrep -fa _engine` after: none. |
| No product behavior change | Both hooks return at once when `BLT_LOOP_TEST_CLOSE_GATE` is not set (code read: `src/loop/engine.rs:826-829`, `src/loop/engine/driver.rs:1760-1766`). Full suite passes. |

## Contract notes

## Checks run

In `/config/workspace/Billet-b190`, default `TMPDIR`:
- `cargo fmt --check`: pass.
- `cargo clippy -q --all-targets -- -D warnings`: exit 0, no output.
- `cargo test -q`: exit 0; results 14, 0, 62, 732 (1 ignored), 23, 0, 0 passed, 0 failed.
- `pgrep -fa _engine`: no process.
- Mutants: 2 (above), 3 runs each, plus 1 run each to name the failing test. Scratch copies were in the worktree's `tmp/` and are deleted.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b190
Branch: b190-one-loop-engine-with-two-modes-work-and-cruise
Fingerprint: HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff f9de5945a591 untracked e69de29bb2d1
Change: 636532c247917ea606afd0635ccbc8148c580e34
Change base: bc18b82c1b5b836a4b15601dc0a8285269b00c67
Change tree: 2c4e842877203102e565b003422fad2a0f47e3d3
