# Audit: B134, round 08 (lead)

## Verdict

accepted

## Code state

The worktree matches the handoff:
`HEAD af03984758576b0a87bb9485471e83d6d47db9d2 diff 364c67830238 untracked e69de29bb2d1`.
`git status --short` after the probes showed only the three files from the handoff.

## Findings

None in the agreed scope.

## Verified claims

- Round 07 D1: `tests/cli.rs:29593-29619,29632-29653` checks both
  times for staged deletions. The mock merge runs, both tips reach the
  expected commit, and both deletions stay staged. Restoring the round
  07 check in a copy makes both tests fail: the early case does not
  merge, and the late case merges but does not fast-forward.
- The new file of a deleted issue still stops receive.
  `tests/cli.rs:29606-29630,29657-29659` checks that neither tip moves
  and that the new file and both staged deletions stay. A mutant that
  uses the old issue in `HEAD` for new documents lets the mock merge
  run and fails the test. The orphan test at `tests/cli.rs:29368` passes.
- A local Git probe used the real path checker with a closed issue.
  It passed disjoint unstaged deletions and refused a clash with an
  upstream path not in the PR diff. It refused an added document that
  was removed from the working copy but still in the index (`AD`).
  In the disjoint case, plain Git kept the staged edit and the unstaged
  deletion of a tracked document on fast-forward. These checks used
  probes, not mutants.
- Round 07 D2: `tests/cli.rs:28870-28898,28916-28953` checks the draft
  two levels under the checkout path, both tips, and `Next:` before
  merge and before fast-forward. The direct-child-only mutant fails
  both tests: `upstream draft` replaces `local draft`. The path check at
  `loop/bin/loop:4159-4172` checks both PR paths and fast-forward paths.
- The unchanged tests at `tests/cli.rs:28565,28669,28759,28958,29006`
  pass. They cover work for another issue, PR issue keys versus
  upstream paths, refusal for a PR file, refusal before fast-forward
  with `Next:`, and refusal for a file outside `.blt/`. No new mutants
  were needed for those unchanged tests.
- `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check`, and
  `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
  The audit used the read-only format check.
  `cargo test --locked --quiet --test cli loop_receive_` passed 39 tests.
  `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each passed 13 library and 361 CLI
  tests. No contract note IDs were listed in the role header.

## Not verified

No live GitHub merge ran. Work on nested checkouts beyond refusal on
path overlap is outside this issue, as noted in `blt show B134`.
