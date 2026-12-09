# Audit: B134, round 03 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `07f5641b98ba59c76b30c2e5dbdfbfd50edbc146`,
diff `fa5e1fc0e56b`, untracked `e69de29bb2d1`. `git status --short`
listed the same three changed files after the probes.

## Findings

### lead-1 (P1) Receive moves main during a local revert

- Where: `loop/bin/loop:4073`, `loop/bin/loop:6070`,
  `loop/bin/loop:6110`.
- Problem: The local check stops for a merge or cherry-pick, not a
  revert. Receive can move both tips while a local revert is in
  progress. It leaves the staged revert and `REVERT_HEAD` on the
  new local tip.
- Reproduce: In a copy of the fixture at `tests/cli.rs:28870`, use
  `git revert local-work` instead of `git cherry-pick local-work`.
  Resolve and stage only the other issue's file. Check that
  `REVERT_HEAD` exists and run `receive 7 --no-audit`. The probe
  got exit 0 and `Main: fast-forwarded`; both tips moved to the
  PR head. `REVERT_HEAD` and the staged path stayed.
- Expected: Stop before calling the merge. Keep both tips, the
  revert state and the staged file. Say to finish or stop the revert
  before retrying. If a revert starts during the remote merge, keep
  local `main` in place and keep `Verdict: merged`.

### lead-2 (P2) New issue checks miss intent to add and staged bytes

- Where: `loop/bin/loop:4123-4132`.
- Problem: The check omits status ` A` and reads only the worktree
  for status `AM`. A new issue can pass with bad bytes in either
  place.
- Reproduce: Write `not an issue` to `.blt/open/1abcab.md` in a
  test repo and run `git add -N -- .blt/open/1abcab.md`.
  With the same `git status` command as receive, the record starts
  with ` A`. The unchanged `receive_check_main_changes` returned 0,
  but returned 2 for the same file when untracked or fully staged.
  In a copy of the fixture at `tests/cli.rs:29128`, add an issue
  with `blt add`, stage `not an issue` at its path, then restore
  the valid bytes only in the worktree. Run `receive 7 --no-audit`.
  Both tips moved and `git show :<path>` still had the bad bytes.
- Expected: Check new files marked with `git add -N`. For a staged
  addition, check its staged bytes as well as its worktree file.
  Refuse a bad new issue at both the early and final checks.

## Verified claims

- `tests/cli.rs:28643`: another issue's linked session can stay
  active. Its staged claim, unstaged note and new document stay
  as `main` moves. The test caught a mutant that blocked the session.
- `tests/cli.rs:28733`: a change to the PR file and a new document
  of the PR issue each stop before the merge. The test caught a
  mutant that ignored keys and checked only path overlap.
- `tests/cli.rs:28781`: an edit made during the mock merge stays;
  only the remote tip moves. The result is `Verdict: merged` with a
  pull command. The test caught a mutant that omitted the incoming
  paths at the final check.
- `tests/cli.rs:28539`: `dirty.txt` stops receive with the dirty
  checkout message. No mutant: the assertion is not new or changed.
- `tests/cli.rs:28828`, `tests/cli.rs:28870`: the local merge and
  early cherry-pick cases keep the local state and both tips. For
  the late cherry-pick only the remote tip moves. The tests caught
  separate mutants that ignored `MERGE_HEAD` and `CHERRY_PICK_HEAD`.
- `tests/cli.rs:28983`, `tests/cli.rs:29101`: the orphan document
  stops receive and stays. The late document of another issue stays
  and `main` moves. The tests caught mutants that skipped document
  checks or refused a late document of another issue.
- `tests/cli.rs:29015`, `tests/cli.rs:29128`: a bad untracked issue
  stops at both checks. A valid untracked issue stays with the same
  bytes as `main` moves. The tests caught mutants that skipped new
  issue checks or refused a valid untracked issue. The probes for
  ` A` and `AM` found the gaps in `lead-2`; no mutant for these probes.
- `sh -n loop/bin/loop`, `git diff --check`,
  `cargo fmt --all -- --check`,
  `cargo clippy --locked --all-targets --quiet -- -D warnings`,
  `cargo test --locked --quiet`, and
  `cargo +1.89 test --locked --quiet` passed. Each full run passed
  353 CLI tests. No mutants for gates or the text in `loop/README.md`.
- The handoff has no contract notes. The round 02 checks for a
  cherry-pick and a bad untracked addition pass in the named cases.

## Not verified

No live GitHub merge was run. The tests and probes used local repos
and a mock `gh`.
