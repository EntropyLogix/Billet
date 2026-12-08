# Audit: B134, round 07 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: `HEAD af03984758576b0a87bb9485471e83d6d47db9d2`,
diff `bc1353ba27ed`, untracked `e69de29bb2d1`. `git status --short`
after the probes showed only the three files from the handoff.

## Findings

### lead-1 (P1) Receive refuses tracked file deletions for another issue

- Where: `loop/bin/loop:4160-4171`.
- Problem: The check looks for the owner of every changed document in
  the working copy. A tracked document that is deleted with its tracked
  issue file still belongs to that issue. The working copy has neither
  file, so the check treats the deleted document like an orphan.
- Reproduce: In a copy of the CLI test setup, commit and push two issues
  and a handoff document for the second issue. Make PR 7 change only the
  first issue. Stage the removal of the second issue file and its
  handoff with `git rm`. Run `receive 7 --no-audit`. It exits 2 with
  `main has changes that are not committed.` and `Verdict: not merged`;
  the mock merge is not called and neither tip moves. A separate
  `git merge --ff-only` probe with disjoint changes kept both staged
  deletions and advanced the local tip.
- Expected: Receive merges the PR and fast-forwards local `main` with
  both deletions still staged. It still refuses new documents with no
  issue and any overlap with incoming paths.

### lead-2 (P2) The nested checkout tests miss deeper paths

- Where: `tests/cli.rs:28867-28895`, `loop/bin/loop:4146-4150`.
- Problem: Both tests put `local.md` one level below the status
  directory. They pass if the overlap check matches only direct
  children, although round 06 D1 protects all paths under the directory.
- Reproduce: In a scratch copy, limit the descendant match to direct
  children. `cargo test --locked --quiet --test cli loop_receive_checks_nested_checkout_`
  still passes both tests. Repeat the setup with `nested/deep/local.md`
  and the same ignore rule for that file. The outer Git status still
  lists only `nested/`. The real checker stops; the mutant lets Git
  fast-forward and replace the local draft.
- Expected: The tests check a path at least two levels below the status
  directory. They catch this mutant both before the mock merge and
  before the fast-forward.

## Verified claims

- Round 06 D1: both nested checkout tests pass with the fix. Without
  the trailing slash trim, both fail at the draft assertion
  (`tests/cli.rs:28913`): `upstream draft` replaces `local draft`.
  The assertions check both tips, the mock merge, `Verdict:`, and `Next:`.
  A separate CLI probe with a deeper file passes with the real code at
  both stages. The direct-child mutant survives; see `lead-2`.
- Disjoint work and upstream paths: `tests/cli.rs:28666-28751` checks
  the live linked loop, the local tip, the staged claim, the unstaged
  note, and the new document. The test does not read the remote ref
  directly; a probe with that assertion confirmed the remote tip too.
  Reversing the linked worktree check makes the test fail. The test at
  `tests/cli.rs:28756-28857` checks the exact upstream path, both tips,
  and that a disjoint change with the same upstream issue key can stay.
- Conflicts: the test at `tests/cli.rs:28955-28998` checks refusal for
  the PR file and for a different file of the PR issue. Dropping the PR
  issue key check lets the second case merge and fails the test. The
  test at `tests/cli.rs:29003-29044` checks refusal after the mock merge,
  both tips, the local edit, and `Next:`. Dropping the path check before
  the fast-forward makes the test fail: the local change reaches
  `git merge` instead. The unchanged assertion at `tests/cli.rs:28562-28564`
  checks refusal for `dirty.txt` outside `.blt/`; no mutant was needed
  for that unchanged test.
- `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check`, and
  `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
  No format command that writes files ran in the audit.
- `cargo test --locked --quiet --test cli loop_receive_` passed 36 tests.
  `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each passed 13 library and 358 CLI
  tests. The probes used local repos and mock `gh`.
- No contract note IDs were due in this round. The text and gate checks
  used the diff and the commands above, not mutants.

## Not verified

No live GitHub merge ran.
