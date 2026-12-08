# Audit: B134, round 05 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `af03984758576b0a87bb9485471e83d6d47db9d2`,
diff `6e76686c6ec1`, untracked `e69de29bb2d1`. No contract notes were
listed.

## Findings

### lead-1 (P1) An upstream document can block work on another issue

- Where: `loop/bin/loop:4128-4152`, `6174-6175`, `6329-6330`.
- Problem: Receive uses the same paths to check file overlap and to
  find the issues changed by the PR. The list also has upstream
  changes that are not in the PR. A path on `origin/main` can block
  local work on its issue even when the paths do not overlap.
- Reproduce: Keep local `main` one commit behind `origin/main`. That
  commit adds only `.blt/docs/<other>/upstream.md`. Add a local note to
  `.blt/open/<other>.md`, and take a PR based on `origin/main` that
  edits only `.blt/open/<incoming>.md`. A test with local Git repos
  and mock `gh` checked both diffs. Receive left the note in place
  but exited 2 with `Verdict: not merged` and the dirty checkout
  message.
- Expected: Take the PR, fast-forward local `main`, and keep the local
  note. A path conflict with an upstream change must still stop it.

### lead-2 (P2) Tests miss the last pick and a revert with no head ref

- Where: `loop/bin/loop:4080-4085`, `tests/cli.rs:29003-29028`.
- Problem: The headless cherry-pick test stops on the first of two
  picks. The revert test only reaches the `REVERT_HEAD` check.
  The tests pass if the sequencer check needs two lines in `todo`,
  or if it calls a headless revert a cherry-pick.
- Reproduce: In the headless test, apply the non-conflicting note
  first. The title conflict now leaves one line in `sequencer/todo`.
  For the other case, use a multi-commit `git revert --no-commit`,
  stage the conflict resolution, then run `git reset --soft HEAD`.
  Git keeps `sequencer/todo` and removes `REVERT_HEAD`. Both added
  tests pass on the handoff, early and late. Each fails on its mutant.
- Expected: The checked-in tests catch both faults. They check the
  operation name, both tips, the staged blob, and the pending state.

### lead-3 (P2) Tests miss a Git operation started while receive waits for CI

- Where: `loop/bin/loop:6102-6105`, `tests/cli.rs:29075-29081`.
- Problem: The headless test starts the operation before receive or
  inside the mock merge. It still passes if the operation check just
  before `gh pr merge` is removed.
- Reproduce: Start and stage the same headless cherry-pick from the
  mock `check-runs` reply. Return the usual check data. The handoff
  code stops before the mock merge. With only the check at
  `receive_merge_and_confirm` removed, the mock merge is called and
  the test fails.
- Expected: A test starts a local Git operation after preflight and
  checks that receive does not call `gh pr merge`. Both tips, the
  staged file, and the operation stay. `Next:` says to finish or
  stop the operation and retry.

## Verified claims

- The linked session can run while local `main` moves. The staged
  claim, unstaged note, and document stay (`tests/cli.rs:28659`).
  Inverting the session key check made the test fail.
- A local edit to the PR file or a new document of the PR issue stops
  receive (`tests/cli.rs:28749`). Keeping path overlap but dropping
  the issue key check made the test fail. A PR file edited during
  the mock merge stays, only the remote tip moves, and `Next:` gives
  the pull command (`tests/cli.rs:28797`). Dropping incoming paths
  from the last check made the test fail.
- Round 04 D1: A cherry-pick with no head ref and a pending `git am`
  stop before the mock merge or before the local fast-forward
  (`tests/cli.rs:29003`). The test checks the tips, blob, pending
  state, verdict, and `Next:`. Requiring a nonempty `git am` marker
  made it fail. The original test missed the mutants for the last
  pick, the revert with no head ref, and the check after CI. The
  probes above caught them. In a copy without the two new marker
  checks, the original test failed on its first cherry-pick case:
  receive merged and moved local `main`.
- The orphan document and the bad staged issue stop receive
  (`tests/cli.rs:29131`, `29249`). Skipping untracked documents in
  the local issue check and checking the staged blob only when the
  worktree matches it each made the test for that check fail.
- The suite also passed the unchanged outside-path stop, the local
  merge and head ref stops, the bad new issue stop, and the cases
  that keep a late document or a valid new issue (`tests/cli.rs:28555`,
  `28844`, `28886`, `29163`, `29334`, `29361`). No new mutants for
  these cases: they use the guards checked by the probes and mutants
  above or cover unchanged behavior.
- `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check`, and `cargo clippy --locked --all-targets --quiet
  -- -D warnings` passed. The receive suite passed 33 tests. Both
  `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`
  passed 13 library and 355 CLI tests. No mutants for gates or README
  text. The probes and mutants ran in fresh copies; Git status in
  the worktree still shows only the three handoff paths.

## Not verified

- No live GitHub merge. The tests use local Git repos and mock `gh`.
