# Lead audit: B280, round 01

Code: matches the handoff (HEAD 99fc276, diff 4d25d23c5a12). No other auditor reports.

## Contract notes

The handoff lists none. The issue notes (seq equal to last seq test; B283 staged .blt/loop.json tests) are "more small tests" from the navigator and are not in the contract text "Done when"; they are not covered. See lead-1.

## Findings

### lead-1 (P3, normal use)
Place: issue notes of B280 (2026-12-23 06:22 and 07:26), `tests/cli.rs`.
Two notes add small tests (channel record with seq equal to last seq; receive with a staged `.blt/loop.json`, also one overlapping the pull request paths). The handoff does not say they are done or left out. The contract body and "Done when" do not name them.
Expected: the person decides whether they stay in B280 or go to their own issue.

### lead-2 (P3, normal use)
Place: `src/loop/cruise.rs:2630` and `:2735`.
The fix holds the read guard until after the publish. The test only needs the short wait for the guard in `lock_cruise_end_for_replace`.
Reproduced: in a copy, I took the guard and released it at once (replaced with an unlocked file). The new test still passed (1 passed). So "hold until the publish" has no test; only "wait for the guard once" has.
Expected: a test where a second wait starts between the old end output and the publish, or the person accepts the hold as extra safety without a test.

## Verified claims

- Item 1: `wait_mode_uses_the_given_wake_minutes` ran and passed. The assert is `Some(Duration::from_secs(420))`; a fixed 50 gives 3000 and fails. The handoff shows that run; I did not repeat it.
- Item 2: `cargo test --locked --test cli loop_cruise_wait_prints_each_step_once` passes. Mutant (guard not held to the publish): survived, see lead-2. Pre-fix failure is claimed in the handoff; not repeated.
- Lock order: `read_guard` before the end lock in `lock_cruise_end_for_replace`; no deadlock found by reading. Not probed under load.
- Mutants: point 1 by reading (exact assertion); point 2 one mutant, survived (lead-2).
- Files, mid-change failure, other loops, submodules/renames, other OS/git/case, run started again: not used here, because the change adds one guard in the existing lock path and one test; the test covers a run started during a wait. Windows clippy was run by the developer (claimed, not repeated).
- Gates (fmt, clippy, full suite): not rerun; the handoff claims pass.

## Not verified

- Full test suite and Windows clippy (README gates would confirm).
- The mutant copy `tmp/mut-b280.YZOC` in the project is not deleted: the removal was blocked. A person can delete it.

## Verdict

accepted (no P1 or P2 finding; lead-1 and lead-2 are P3)
