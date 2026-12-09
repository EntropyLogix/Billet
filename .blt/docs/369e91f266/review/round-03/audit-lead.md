# Audit: B136, round 03 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B136` matched the handoff: HEAD
`20c7dbd54f1362074fca069cccec6b905f2fdd5b`, diff `d171f4de4138`,
untracked `e69de29bb2d1`. The live worktree did not change during the audit.

## Findings

### lead-1 (P1) Contribute refuses a tip from two rebases it could take in order

- Where: `loop/bin/loop:7966-7977`.
- Problem: `contribute` first tries one rebase from the old local PR base
  to the last candidate base. Two valid `receive` rebases can succeed
  when that one rebase fails. The checks for a chain of bases do not run
  if the first rebase fails.
- Reproduce: In a copy, send a one-line edit near the start of a 100-line
  file. Rename the file upstream, run `receive` until it pushes, then sync
  the fork. Change the last 90 lines upstream, run `receive` until it
  pushes again, and sync the fork again. Leave the local PR branch at
  the tip first sent by `contribute`. The probe confirmed that the second
  pushed tip and fork `main` have the same file with both edits.
  `contribute` still says `origin has a commit on ... that blt-loop did not push`.
- Expected: Accept the proven tip from the two rebases. Use a lease on
  that exact tip and update the same PR without moving upstream.

### lead-2 (P2) No test rejects a number change that also adds a file

- Where: `loop/bin/loop:8083-8084`, `tests/cli.rs:26070-26119`.
- Problem: The test adds a note to the issue file. The issue byte check
  catches that even when the check on changed paths is gone.
- Reproduce: In a copy, drop only the check that `fn_changed` equals
  `fn_path`. `cargo test --locked --quiet --test cli loop_contribute_again_accepts_a_candidate_pushed_by_receive`
  still passes.
- Expected: Keep the test for the extra note. Also test a `Renumber`
  with the right issue file but a change to a second path. Refuse it
  before a push or PR edit.

### lead-3 (P2) The retry test does not cover two equal close notes

- Where: `loop/bin/loop:2186-2200`, `tests/cli.rs:25950-25969`.
- Problem: The test uses a code commit in round 01 in both cases, so
  the note from round 02 always differs from the old one. It cannot
  tell a note kept from an old close from one kept from a failed close.
- Reproduce: In a copy, set `cc_prior` to empty in
  `close_code_note_recorded`. `cargo test --locked --quiet --test cli loop_closer_retries_the_worktree_finish_after_reopen`
  still passes.
- Expected: Test two empty closes. After the second close fails once
  after cleanup, a retry must close the issue with exactly two
  `code commits: none` notes.

## Verified claims

- Round 02 D1: `tests/cli.rs:25738-25743,25831-25902` checks that sync
  drops the first commit already on upstream, the same PR gets only the
  new code, and an upstream revert causes refusal without moving either
  remote tip. A mutant that drops the tree check failed on the revert.
- Round 02 D2: `tests/cli.rs:26011-26165` passed with zero, one, and two
  number changes, and refused an extra note before a push or PR edit.
  A mutant that drops the issue byte check failed. A mutant that drops
  the path check passed (`lead-2`). The two-rebase probe found `lead-1`.
- `tests/cli.rs:25629-25675,26168-26204` passed: an unknown tip stops the
  push, as does a race during the gates. No mutant: these tests did not
  change. `loop/bin/loop:8227-8233` leases the exact checked tip.
- `tests/cli.rs:25751-25756,25773-25789,25904-25925` passed: reopening
  makes a new worktree at current main, a second `dev` keeps it, both
  closes record their code, and the PR has both changes after a rename.
  Mutants that skip the current handoff or use only the first close
  note failed.
- `tests/cli.rs:25973-26004` passed for retry after cleanup with and
  without code in the second close. The mutant that ignores prior
  closed notes passed (`lead-3`).
- `CONTRIBUTING.md:44-51` and `loop/README.md:496-503` list the required
  fork steps. No mutant: guide text. The handoff has no contract notes
  to check.
- `sh -n loop/bin/loop`, `git diff --check` against the merge base,
  `cargo fmt --all -- --check`,
  `cargo clippy --locked --quiet --all-targets -- -D warnings`,
  `cargo test --locked --quiet --lib --test cli`, and
  `cargo +1.89 test --locked --quiet` passed. Each test suite ran
  13 library and 327 CLI tests.

## Not verified

None.
