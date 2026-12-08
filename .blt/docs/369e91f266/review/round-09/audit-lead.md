# Audit: B136, round 09 (lead)

## Verdict

accepted

## Code state

Matches the handoff: HEAD `1fa99b62da7b7dbde1a8cfbeed50eec8a7f90d75`,
diff `e1ea1ff3ef9b`, untracked `e69de29bb2d1`. The diff from the branch
base has four changed files. The probes and mutants left the worktree
status unchanged.

## Findings

None.

## Verified claims

- Round 08 D1: `loop/README.md:395-405,426-433` gives one rule. In both
  modes, only a handoff from the current run sets the place. The first
  worktree round after reopen starts from the branch checked out in the
  main checkout. Within one run, only a person moves the work by
  editing the two handoff lines. No mutant for the text.
- New worktree: `tests/cli.rs:25745-25759,25777-25780` checks that the
  old worktree and branch are gone, `dev` starts from current main,
  and retry keeps the new worktree. A mutant that skips the first
  handoff after reopen makes the retry refuse.
- Both closes: `tests/cli.rs:25704-25925` checks both code notes and
  commit order after sync, with the old code carried over after a rename
  or already in upstream. It checks refusal after upstream reverts the
  old code. Truncating a note or reversing the note order fails the
  tests. Dropping the upstream tree check lets the reverted code pass
  and also fails the test.
- Close retry: `tests/cli.rs:25930-26007` checks one and two empty closes
  as well as closes with code. A mutant that writes the retry note
  again fails with three notes. A separate probe in a new local repo
  closed round 01 with one commit, reopened it, then rebased three
  round 02 commits before a fast-forward. The first `close --finish`
  failed at `blt close` after cleanup. After an unrelated main commit,
  the retry closed the issue with exactly two notes and all three
  round 02 hashes in order.
- Known tips: `tests/cli.rs:26011-26228,26232-26414` checks one and two
  `receive` pushes, with and without `Renumber`. It checks the same PR,
  no change to upstream, and both edits in the renamed file in all
  four histories. Skipping replay through an earlier base makes the
  adds and deletes case hit the search limit.
- Refusals: `tests/cli.rs:25629-25666,26011-26228,26418-26452` checks an
  unknown tip, extra Renumber notes and paths, a changed commit message,
  and a tip that moves during the gates. Removing the final comparison,
  dropping the check for extra Renumber paths, or forcing a push without
  a lease each fails its test. The plain unknown-tip test is unchanged.
- Fork guides: `CONTRIBUTING.md:44-51` and `loop/README.md:498-505` list
  sync, reopen, findings as notes, a new round, and contribute. No
  mutant for the text.
- Gates: `git diff --check "$(git merge-base HEAD main)"`,
  `cargo fmt --all -- --check`, and
  `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`
  passed. `cargo test --offline --locked --quiet --lib --test cli` and
  `cargo +1.89 test --offline --locked --quiet` each passed 13 library
  and 331 CLI tests. Both runs include the named tests. No mutant for
  the gates themselves.
- No `Contract notes:` IDs in `blt show B136`; the handoff says `None`.

## Not verified

None.
