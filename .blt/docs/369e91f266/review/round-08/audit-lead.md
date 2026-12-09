# Audit: B136, round 08 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `20c7dbd54f1362074fca069cccec6b905f2fdd5b`,
diff `0f91daa72a1a`, untracked `e69de29bb2d1`. The diff from the branch
base has four changed files. The probes did not change the worktree.

## Findings

### lead-1 (P3) Give one rule for worktree reuse after reopen

- Where: `loop/README.md:395-398,426-432`.
- Problem: The first paragraph says `dev` ignores handoffs from before
  a reopen. The later paragraph says it keeps a place from any handoff
  "In every round" and that only a person moves it. Those rules give
  different answers for a first round after reopen.
- Reproduce: Read both paragraphs with a closed worktree issue in mind.
  After `blt reopen`, the second paragraph tells the reader to expect
  the old place. `tests/cli.rs:25745-25759` instead checks that `dev`
  makes a new worktree at current main and still reuses it in that round.
- Expected: Say in the reuse paragraph that only a handoff from the
  current run of the issue sets the place. Keep the rule for later
  rounds of that run.

## Verified claims

- Round 07 D1: `tests/cli.rs:26232-26414` passed all four histories
  with two real `receive` pushes and no first reflog entry. The test
  for 256 adds and deletes checks both edits, PR 7, and unchanged
  upstream. A mutant that ranks renames with adds and deletes hits the
  search limit. `loop/bin/loop:8031-8033,8071-8108,8196-8205,8316`
  keeps the exact final base first, the 256-attempt limit, the final
  log check, refusal before push, and the lease on the checked tip.
- Refusal: `tests/cli.rs:25629-25666,26011-26228,26418-26452` passed.
  They check the unknown tip, extra Renumber notes and paths, a
  changed commit message, and a move during the gates. Removing the
  final log check, removing the Renumber path check, or forcing the
  push without a lease each makes its test fail. The unknown-tip case
  is an existing test.
- Close and send: `tests/cli.rs:25704-25925` passed. It checks both
  notes and commits in order, no duplicate change when the old change
  is upstream, and a refusal after that change is reverted. A mutant
  that reads only the last note loses the first commit. The retry
  test at `tests/cli.rs:25930-26007` passed with two notes. Ignoring
  the old close in the note count makes the two-empty-closes case
  fail.
- Reopen: `tests/cli.rs:25745-25759` passed. A mutant that uses the
  old handoff refuses because the old worktree is gone. In a copy,
  both end-to-end tests at `tests/cli.rs:25704-25712` also passed
  without the extra commit between `reopen` and `dev`.
- Fork guide: `CONTRIBUTING.md:44-51` and `loop/README.md:497-504`
  list sync, reopen, notes, a new round, and contribute. The worktree
  guide has the conflict in `lead-1`. No mutant for text.
- Gates: `sh -n loop/bin/loop`, `git diff --check "$(git merge-base HEAD main)"`,
  `cargo fmt --all -- --check`, and
  `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`
  passed. Both `cargo test --offline --locked --quiet --lib --test cli`
  and `cargo +1.89 test --offline --locked --quiet` passed 13 library
  and 331 CLI tests each. The full runs include the named contribute tests.
- No `Contract notes:` IDs in `blt show B136`; the handoff says `None`.

## Not verified

None.
