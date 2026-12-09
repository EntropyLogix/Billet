# Audit: B136, round 04 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD 20c7dbd54f1362074fca069cccec6b905f2fdd5b diff 6a7e2eefbaf3 untracked e69de29bb2d1`.
`git status --short` in the issue worktree showed only the same four
changed files before and after the checks.

## Findings

### lead-1 (P1) The search limit rejects a real receive tip

- Where: `loop/bin/loop:8007-8012`, `8050-8057`, `8145-8148`.
- Problem: The search can use all 256 tries on later upstream commits
  before it tries the rename base. The refusal says that blt-loop did not
  push the tip, but `receive` did.
- Reproduce: In a copy, run `loop_contribute_again_replays_two_receives_in_order`
  with two changes: after the first fork sync, expire the reflog of
  `refs/remotes/upstream/main` (`git reflog expire --expire=all` on that
  ref); after the upstream rewrite, add 257 empty upstream commits before
  the second push. Both `receive` pushes, both syncs, and the file checks
  pass. The final `contribute` refuses that tip. The same probe passes
  when only the limit changes from 256 to 1000.
- Expected: `contribute` proves the chain and updates the same PR with
  a lease on the checked tip. It still refuses other unknown tips.

### lead-2 (P3) Worktree mode still describes only the first round

- Where: `loop/README.md:395-404`.
- Problem: The mode guide says that `dev` makes a worktree on the first
  round when no handoff of the issue records one. It does not say that a
  reopen starts a new worktree even when an old handoff records one.
- Reproduce: Compare that text to `loop/bin/loop:904-920` and the reopen
  case at `tests/cli.rs:25745-25756`.
- Expected: The mode guide says that `dev` makes a worktree from the
  current main checkout after a reopen and ignores handoffs from before
  that reopen.

## Verified claims

- Round 03 D1: `loop_contribute_again_replays_two_receives_in_order`
  checks two real pushes, an unchanged local PR branch until contribute,
  the same PR, an unchanged upstream, and both edits in the moved file
  (`tests/cli.rs:26186-26272`). The test fails at final `contribute` with
  only the final base in the search. The probe found `lead-1`.
- Round 03 D2: `loop_contribute_again_accepts_a_candidate_pushed_by_receive`
  accepts real tips with zero, one, or two number changes. It refuses the
  extra note and the extra path in the first `Renumber`, with no push or
  PR edit (`tests/cli.rs:26011-26181`). Removing the one-path check makes
  the refusal assertion fail.
- Round 03 D3: `loop_closer_retries_the_worktree_finish_after_reopen`
  checks two `code commits: none` notes before and after the retry
  (`tests/cli.rs:25930-26007`). Setting `cc_prior` to empty leaves one
  note, and the test fails.
- `loop_contribute_sends_both_closes_after_reopen` checks the two exact
  notes, both commits in order, and both edits after a rename
  (`tests/cli.rs:25715-25925`). Taking only the last note loses the first
  commit and fails the test. The same test checks a new worktree at the
  current main tip and its reuse on a repeat run. Letting `dev` read
  pre-reopen handoffs fails at the missing old worktree.
- `loop_contribute_sends_new_close_when_old_code_is_upstream` checks that
  only the new code is sent and that an upstream revert stops a later
  send (`tests/cli.rs:25830-25902`). No separate mutant: the close-note
  path has a mutant and this test uses real upstream changes.
- The existing unknown-tip test still passes (`tests/cli.rs:25629`).
  The lease uses the exact remote ID from the check (`loop/bin/loop:8260`).
  Replacing the lease with a force push in a copy fails
  `loop_contribute_again_does_not_replace_a_branch_that_moved_during_the_run`
  (`tests/cli.rs:26276`).
- Both fork guides give sync, reopen, notes, a new round, and contribute
  (`CONTRIBUTING.md:44-51`, `loop/README.md:496-503`). No mutant for text.
- No `Contract notes` IDs to check. The gate commands do not need mutants.
  `sh -n loop/bin/loop`, `git diff --check "$(git merge-base HEAD main)"`,
  `cargo fmt --all -- --check`, and
  `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
  `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each passed 13 library and 328 CLI
  tests. `cargo test --locked --quiet --test cli loop_contribute` passed
  20 tests. All gates ran on the final handoff code.

## Not verified

None.
