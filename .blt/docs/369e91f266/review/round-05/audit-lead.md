# Audit: B136, round 05 (lead)

## Verdict

changes needed

## Code state

Matches the round 05 handoff (`HEAD 20c7dbd54f1362074fca069cccec6b905f2fdd5b diff 41b662270e87 untracked e69de29bb2d1`).
The probe and mutants ran in copies. The issue worktree did not change.

## Findings

### lead-1 (P1) The replay limit can reject a tip from receive

- Where: `loop/bin/loop:8007-8009`, `loop/bin/loop:8055-8069`.
- Problem: The proof tries newer bases first and stops after 256 tries.
  Different trees from later commits use up the tries before the proof
  reaches the rename, even when those commits do not touch the issue.
- Reproduce: In a copy, change the 257 empty commits at `tests/cli.rs:26219`
  to commits that each write the loop index to `owner-marker.txt`.
  Keep the reflog expiry. Run `cargo test --locked --quiet --test cli
  loop_contribute_again_replays_two_receives_in_order -- --exact`.
  Both `receive` calls push; the final `contribute` fails with
  `origin has a commit ... that blt-loop did not push`.
- Expected: Prove the real tip and update PR 7 with a lease on that tip.
  Keep both edits and leave upstream unchanged. Still refuse unknown tips.

## Verified claims

- Round 04 D1: the test at `tests/cli.rs:26186` passes with the expired
  reflog and 257 empty commits. It checks the same PR, both edits, and
  no move on upstream. Removing the replay of more than one step fails
  that test. The probe above shows the limit with different trees.
- `tests/cli.rs:25629`, `26011`, and `26293` pass: unknown tips and
  extra changes stop the push; real tips with zero, one, or two
  renumber commits work; a move during the gates stops the push.
  The real receive test fails if the check for a second path is removed.
  The lease uses the checked SHA at `loop/bin/loop:8272`.
- `tests/cli.rs:25704` checks both close notes and both code commits in
  order. It fails when only the last note is read or any old note blocks
  a new one. `tests/cli.rs:25710` checks the first change is not sent again
  when upstream has it, and that a revert stops the send. It fails when
  the proof no longer checks that the upstream tree stays the same.
- `tests/cli.rs:25930` checks retry after removal of the worktree and
  branch. It fails when the count from the last close is ignored.
  `tests/cli.rs:25745-25759` checks the new worktree starts from current
  main and is used again. The test fails if old handoffs may set its path.
- Round 04 D2: `loop/README.md:395-405` agrees with the worktree test and
  keeps the rule for a path or branch that exists. That guide and
  `CONTRIBUTING.md:44-51` give the fork rework steps
  (`loop/README.md:497-504`). Text checks need no mutant.
- No contract note IDs apply. `sh -n loop/bin/loop`, `git diff --check`
  against the base, `cargo fmt --all -- --check`, and
  `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
  The `loop_contribute` group passed 20 tests. Both the stable test gate
  (`--lib --test cli`) and `cargo +1.89 test --locked --quiet` passed
  13 library and 328 CLI tests. Gates need no mutant.

## Not verified

None.
