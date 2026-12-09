# Audit: B136, round 07 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD 20c7dbd54f1362074fca069cccec6b905f2fdd5b
diff 0ccbbf160bbc untracked e69de29bb2d1`. The worktree status stayed
the same after the probes.

## Findings

### lead-1 (P1) Later adds and deletes hide the earlier rename base

- Where: `loop/bin/loop:8019-8021`, `8080-8093`, `8102`, `8191-8199`.
- Problem: The search tries later adds and deletes of an issue path
  before the earlier rename of that path. They can use the whole budget
  before the search tries the base that `receive` used.
- Reproduce: In a copy, use the test
  `loop_contribute_again_replays_two_receives_past_changes_to_the_renamed_file`
  (`tests/cli.rs:26246-26387`). Keep the two real `receive` pushes and
  expire the first upstream reflog entry as in the test. In the 257
  changes after the rewrite, delete `moved.txt` on even steps 0 through
  254 and add the edited version back on odd steps. Keep step 256 as
  written so the final tree is the same. Both `receive` pushes and both
  checks of the final file pass. `contribute` exits 2 with `the search
  limit was reached while checking the tip`. Neither remote ref moves
  and the PR is not edited.
- Expected: Prove this tip, update the same PR with both edits, and
  leave upstream unchanged. Keep the budget, the final replay check,
  and the lease on the tip that was checked. For a tip that cannot be
  proved, keep the refusal.

## Verified claims

- Round 06 D1: The three tests at `tests/cli.rs:26232-26387` accepted
  the two `receive` pushes past empty commits, other file changes, and
  edits to the renamed file. Each checks PR 7, both edits, and the
  upstream ref. Removing the add or delete priority made the last test
  hit the search limit.
- Round 06 D2: `tests/cli.rs:26145-26225` changed only the last commit
  message. It checked the tree and parent, the refusal, unchanged refs,
  no PR edit, and acceptance of the restored tip. Skipping the final
  log check made the test get exit 0 instead of 2.
- Tip checks: `tests/cli.rs:25629-25666`, `26011-26228`, and
  `26391-26425` check the unknown tip, extra notes and paths, and a tip
  that moves during the gates. Removing the Renumber path check let
  the extra path pass. Replacing the lease with a force push let the
  moved tip be replaced. The final log check mutant also checks the
  refusal of a changed issue commit on the right base.
- Both closes and the new worktree: `tests/cli.rs:25704-26007` checks
  the new worktree at current main, both notes in order, both code
  commits, the case where the old change is upstream, and the retry
  after a failed close. Tests caught each mutant in a separate run:
  reuse the old handoff, read only the last note, skip the second
  note, write the retry note again, drop the replay map lookup, and
  assume the old change is always upstream.
- Guides: `CONTRIBUTING.md:44-51` and `loop/README.md:497-504` give
  sync, reopen, notes, a new round, and contribute. The mode guide
  (`loop/README.md:395-405`) describes the new worktree. No mutants:
  these points are text.
- `sh -n loop/bin/loop`, `git diff --check` against the merge base,
  `cargo fmt --all -- --check`, and locked offline Clippy with
  `--all-targets -- -D warnings` passed. The locked offline tests
  passed: 22 contribute tests, 13 library and 330 CLI tests, and the
  full set again with Rust 1.89. No mutant for a gate: the commands
  themselves are the checks.

## Not verified

None.
