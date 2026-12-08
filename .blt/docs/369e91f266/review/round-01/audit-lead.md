# Audit: B136, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `1fa99b62da7b7dbde1a8cfbeed50eec8a7f90d75`,
diff `0df67317102b`, untracked `e69de29bb2d1`. The probes used separate
local repos. `git status --short` still shows the same four changed files
in the worktree.

## Findings

### lead-1 (P1) A file rename upstream can block the second contribution

- Where: `loop/bin/loop:7777-7803` (`fork_code_commits`).
- Problem: `sync` can replay the first close's code under a new path.
  Its commit hash and change hash then differ from the note.
  `contribute` stops before it checks the lease, even though the local
  branch has the old code under its new name.
- Reproduce: In a local fork, append a line to `code.txt`, close, and
  contribute. On upstream, rename `code.txt` to `moved.txt`. Rebase the
  pushed PR branch with the `receive` rebase flags and set the fork's PR
  branch to that tip. Sync, reopen, add `fix.txt`, and close again. Check
  that `moved.txt` has the first round's line and both notes are present.
  `contribute` stops with `no single commit in upstream/main..main has its
  change` and leaves the PR tip in place. The same probe with an upstream
  addition instead of a rename updates the same PR and sends `fix.txt`.
- Expected: When the replay has no conflict and the tip passes the lease
  check, update the PR with both rounds' code, including the change to
  `moved.txt`.

### lead-2 (P1) The second close can fail on retry after a fast-forward

- Where: `loop/bin/loop:1525-1547`, `loop/bin/loop:2241-2255`, and
  `loop/bin/loop:2399-2404`.
- Problem: After the branch is removed, the proof search excludes the
  handoff HEAD when it is the merge base. If main is at that HEAD, the
  search is empty even though the accepted code is on main.
- Reproduce: Close a worktree round and reopen the issue. Commit a new
  file before the second handoff. Run `close ID`, then merge the issue
  branch into main with `--ff-only`. Make `blt close` alone fail on the
  first `close ID --finish` call. The worktree and branch are gone and
  both code notes are present. Restore `blt close` and retry. It stops
  with `the accepted code of round 02 is not seen on main`; the issue
  stays in review and main is still at the audited commit. A separate
  probe also hit this refusal when the second close had no code change.
- Expected: Finish the close after the first failure is gone. Keep one
  note for each close. Do not ask for a merge that is already done.

## Verified claims

- Receive tip and lease: `tests/cli.rs:25766` covers a candidate actually
  pushed by `receive`, with and without a number change. It checks that
  the same PR is updated and upstream is unchanged. A mutant that rejects
  all new tips failed on the valid candidate.
- Unknown tips: `tests/cli.rs:25766` rejects a `Renumber` commit with an
  added note. A mutant that skips the check let that tip through.
  The existing tests at `tests/cli.rs:25625` and `tests/cli.rs:25899`
  cover an unrelated tip and a move during the gates.
- Close notes and commit order: `tests/cli.rs:25677` checks both exact
  notes, the order of both code commits, and the two files on the pushed
  branch. Mutants that skip the new note or read only the last note each
  failed. The test has no upstream rename; see `lead-1`.
- Reopen: `tests/cli.rs:25677` also checks removal of the first worktree
  and branch, and that the next `dev` starts from current main. A mutant
  that reads old handoffs failed at that `dev`.
- Retry: the existing `tests/cli.rs:25541` injects a close failure in a
  checkout and checks that the retry leaves one note. No mutant: the
  test is unchanged and the worktree case was checked with a probe.
  That case fails; see `lead-2`.
- Guides: `CONTRIBUTING.md:44` and `loop/README.md:496` give sync,
  reopen, findings as notes, a new round, and contribute. No mutant for
  guide text. No contract notes were listed for this round.
- Gates passed: `sh -n loop/bin/loop`, `git diff --check` against the
  merge base, `cargo fmt --all -- --check`, `cargo test --locked --quiet
  --lib --test cli` (13 library, 325 CLI), `cargo +1.89 test --locked
  --quiet` (13 library, 325 CLI), and `cargo clippy --locked --quiet
  --all-targets -- -D warnings`.

## Not verified

No live GitHub calls. The CLI tests use local Git remotes and a stub
for `gh`.
