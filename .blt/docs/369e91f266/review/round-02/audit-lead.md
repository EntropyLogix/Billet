# Audit: B136, round 02 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `1fa99b62da7b7dbde1a8cfbeed50eec8a7f90d75`,
diff `1cc49ba5d6a5`, untracked `e69de29bb2d1`. Git status did not change
after the gates and probes.

## Findings

### lead-1 (P1) A first-close change already on upstream blocks the new close

- Where: `loop/bin/loop:7664`, `loop/bin/loop:7835-7856`.
- Problem: `sync` leaves out a local code commit when upstream already has
  its change. `contribute` then looks for the old close note's change only
  in `upstream/main..main`, so it refuses before it can send the new code.
- Reproduce: In a copy of the test at `tests/cli.rs:25704`, after the first
  `contribute` have the owner make the same change to `code.txt` in a
  separate commit instead of renaming the file. Run `receive` and check
  that it pushes a candidate. Sync, reopen, and close with `fix.txt` as
  in the test. The copied test fails at the second `contribute`:
  `no single commit in upstream/main..main has its change`.
- Expected: When the old code is proved to be in the upstream base, do not
  send it again. Update the same PR with the new code and keep the old
  code in the result. Still stop when the change cannot be proved.

### lead-2 (P1) The second push by receive can block contribute

- Where: `loop/bin/loop:7962-7973`, `loop/bin/loop:8032-8035`.
- Problem: `receive` can add one `Renumber` each time it runs on a new
  upstream base. `contribute` rejects the tip after two such pushes because
  it allows at most one extra commit after the last tip the fork pushed.
- Reproduce: Start with the `renumber` case at `tests/cli.rs:25904`.
  After the first `receive` pushes a candidate, add another issue
  upstream and run `receive` again on the same PR. Use a failed CI run
  each time to keep the PR open. The probe checked that both runs pushed
  and that the tip had two `Renumber Mine` commits. `contribute` then
  says `origin has a commit on contribute/KEY that blt-loop did not push`.
- Expected: Accept the tip when the sequence of changes by `receive` is
  proved for the same issue. Lease that exact tip. Keep refusing other
  changes and stop if the tip moves.

## Verified claims

- D1 from round 01: the named test at `tests/cli.rs:25704` passed. It
  checks the same PR, commit order, `moved.txt`, `fix.txt`, and no change
  to upstream. A mutant returned the last local commit instead of the
  mapped commit. The test caught it at the commit-order assertion.
- D2 from round 01: the named test at `tests/cli.rs:25823` passed. It
  checks both a code change and an empty change, fails `blt close` after
  cleanup, and checks the two exact notes after the retry. A mutant
  broke the check for a note from the current close. The test caught
  the extra note. A separate probe with two empty closes also passed:
  the retry kept exactly two `code commits: none` notes.
- Fresh worktree: `tests/cli.rs:25727-25732` checks that the new HEAD
  equals current main and that the next `dev` keeps the worktree.
  A mutant started the worktree at the parent of main. The test caught
  the wrong HEAD.
- Tip and lease: `tests/cli.rs:25904` passed with and without `Renumber`.
  A mutant skipped the check of the renumbered issue bytes. The test
  caught the acceptance of the extra note. The tests at
  `tests/cli.rs:25629` and `tests/cli.rs:26037` passed and check that the
  remote does not move on refusal or a race. No separate mutant for
  these unchanged tests.
- Guides: `CONTRIBUTING.md:44-51` and `loop/README.md:496-503` give
  sync, reopen, notes, a new round, and contribute. No mutant for text.
- `sh -n loop/bin/loop`, `git diff --check "$(git merge-base HEAD main)"`,
  `cargo fmt --all -- --check`,
  `cargo test --locked --quiet --lib --test cli`,
  `cargo +1.89 test --locked --quiet`, and
  `cargo clippy --locked --quiet --all-targets -- -D warnings` all passed.
  The test gates passed 13 library and 326 CLI tests. No mutant for the
  gates. The role printed no contract note IDs.

## Not verified

None.
