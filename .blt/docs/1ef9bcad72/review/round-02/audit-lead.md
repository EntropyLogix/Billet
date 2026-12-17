# Audit lead: B187, round 02

Code: matches the handoff (HEAD 473ed1d, diff 83f79d167a0e).

## Previous decision
- lead-1: done. `src/hold.rs:188-202` keeps the left-behind stop. Test `number_hold_acquire_refuses_a_left_behind_hold` (`tests/cli.rs:3271-3287`) asserts the exact message and that the file stays. `loop/README.md:555-557` has the new line.
- lead-2: accepted, note present in the issue.

## Verified claims
- `cargo fmt --check`: pass. `cargo clippy --locked --all-targets -D warnings`: pass. `cargo test --locked`: all pass (622 cli, 23 loop_prompts, 1 ignored).
- Mutant (in a temp copy): inactive hold is removed and acquire continues. `cargo test --test cli number_hold`: the new test FAILED at `tests/cli.rs:3281`. Caught. Copy deleted.
- Concurrent acquire test (`tests/cli.rs:3230-3268`): 16 rounds, one acquire succeeds, the other gets the active message; covered by the full run.
- Contract notes: none in the handoff, none in the issue.

## Findings
None.

## Not verified
Hard link support on other file systems (accepted in lead-2).
