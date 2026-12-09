# Audit: B134, round 04 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `07f5641b98ba59c76b30c2e5dbdfbfd50edbc146`,
diff `3bd428ea10e6`, untracked `e69de29bb2d1`. No contract notes were listed.

## Findings

### lead-1 (P1) Receive can move main during a local Git operation

- Where: `loop/bin/loop:4073`, `loop/bin/loop:6094`,
  `loop/bin/loop:6134-6169`.
- Problem: The operation check looks only for `MERGE_HEAD`,
  `CHERRY_PICK_HEAD`, and `REVERT_HEAD`. A multi-commit
  `git cherry-pick --no-commit` that stops on a conflict can leave
  `.git/sequencer/todo` but none of those refs. A patch stopped by
  `git am` leaves `.git/rebase-apply/applying` but none of those refs.
  Once the conflict is staged, the file check accepts the other issue's
  change. Git can then move `main` while the operation is still open.
- Reproduce: In a local repo with two issues, make a PR tip that edits
  the first issue. On `main`, start `git cherry-pick --no-commit A B`
  with commits that conflict on the second issue, then stage its
  resolution. Repeat in a fresh repo with `git am` and a patch that
  conflicts on that issue. In both probes `git status` said the
  operation was in progress and only the second issue was staged.
  The unchanged `receive_check_main_operation` and
  `receive_check_main_changes` both returned 0; the same
  `git merge --ff-only` used by receive moved `HEAD` and left the
  pending operation in place.
- Expected: Stop before the remote merge if either operation is
  already in progress. If it starts during that merge, keep
  `Verdict: merged` but leave local `main`, the index, and the operation
  in place. Say to finish or stop the operation before retrying or
  pulling, as for the other local Git operations.

## Verified claims

- Another issue's linked session can keep running; its staged claim,
  unstaged note, and document stay as `main` moves (`tests/cli.rs:28656`).
  Reversing the session key check made the test fail.
- An edit to the PR file or a document of the PR issue stops the
  remote merge (`tests/cli.rs:28746`). Removing the issue-key check
  while keeping path overlap made the test fail. A late edit to the PR
  file stops local `main` from moving and prints the pull command
  (`tests/cli.rs:28794`). Removing the incoming paths from the last
  check made the test fail.
- A local merge stops before the remote merge (`tests/cli.rs:28841`).
  The cherry-pick and revert ref cases stop early and late as required
  in round 03 D1 and the prior decisions (`tests/cli.rs:28883`).
  Dropping either ref check made that test fail. The probes for other
  forms of pending operations found `lead-1`.
- The round 03 D2 tests cover bad intent-to-add bytes, bad staged
  bytes with a valid worktree file, and a bad staged file made during
  the mock merge (`tests/cli.rs:29118`). Dropping either the staged
  check or the intent-to-add check made the test fail.
- The dirty path outside `.blt/`, orphan document, and bad untracked
  issue stop as tested (`tests/cli.rs:28552`, `29000`, `29032`).
  A late document and valid new issues stay (`tests/cli.rs:29203`,
  `29230`). No more mutants for these path and ownership checks:
  a local probe also checked outside, orphan, and same-issue paths
  with spaces and a newline, and kept a valid untracked,
  intent-to-add, then staged issue and an unrelated document.
- `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check`, and `cargo clippy --locked --all-targets --quiet
  -- -D warnings` passed. `cargo test --locked --quiet --test cli
  loop_receive_` passed 32 tests. `cargo test --locked --quiet` and
  `cargo +1.89 test --locked --quiet` each passed 13 library and
  354 CLI tests. No mutants for gates or README text.

## Not verified

- No live GitHub merge. The CLI tests use local Git repos and mock `gh`.
