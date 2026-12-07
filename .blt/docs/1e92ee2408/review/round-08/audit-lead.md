# Audit: B112, round 08 (lead)

## Verdict

changes needed

## Code state

The code matches the handoff: `HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff 6e8a08a6a5e1 untracked e69de29bb2d1`.
I read the six changed files against `git merge-base main HEAD`. There
are no untracked files or contract note IDs.

## Findings

### lead-1 (P1) Main close can undo a submodule change on main

- Where: `loop/bin/loop:682-697,1395-1405,1631-1646`.
- Problem: The fingerprint can hide a submodule at the wrong commit.
  The temporary index still adds its checked-out commit. When main
  moved, the closer can add that change to the list of accepted files
  and commit it as part of the issue.
- Reproduce: In a test repo in main mode, hand off an edit to
  `accepted.txt` with a checked-out submodule at commit A. Set
  `diff.ignoreSubmodules=all`. Commit gitlink B on main with
  `git update-index --cacheinfo`, without updating the submodule
  checkout. The diff and untracked parts of `blt-loop fingerprint` stay
  the same. `close ID` says the code matches, asks for gates and lists
  `accepted.txt lib` in the commit command. A gate that checks for
  `good` in `lib/gate.txt` passes on A, not B. Save the pass and run
  the printed commit and finish steps. `git show` with
  `diff.ignoreSubmodules=none` shows the close code commit changed
  `lib` from B back to A. The issue is closed.
- Expected: Do not treat the wrong submodule commit as accepted work.
  Stop before saving the file list or giving the commit steps until the
  submodule matches main. Then check the gates on B and keep the
  accepted file list to `accepted.txt`.

### lead-2 (P1) Branch close can save a pass for the wrong submodule

- Where: `loop/bin/loop:1391-1393,2007-2052,2300-2319`;
  `loop/roles/closer-branch.md:10-17`.
- Problem: The base check sees a changed gitlink, but the check and
  save only use the Git base and branch tip. They can take a gate
  pass from a checkout that still has the old submodule commit.
- Reproduce: In a test repo in branch mode, start with an initialized
  submodule at commit A in both checkouts. After handoff and the code
  commit, update the submodule on main to B and commit the new gitlink.
  Set `diff.ignoreSubmodules=all` and run the printed rebase. The
  linked worktree looks clean and its branch records B, but the
  submodule checkout stays at A. `--check-base` lists the new commit
  and says `Gates: run again`. A gate that checks for `good` in
  `lib/gate.txt` passes in the linked worktree and fails on B. Use the
  printed save command: it says `Gates: saved`. The next check says
  `Gates: still valid`. The printed fast-forward merge succeeds and
  the same gate fails on the merged code.
- Expected: Do not let a gate check or save count a pass from A for
  the code that records B. Check the submodule at the rebased commit
  before running gates, and stop if the checkout does not match.

## Verified claims

- Round 07 D1 in main mode: `tests/cli.rs:15058,15153-15203` checks the
  old save and finish after a new check, both indexes, HEAD, review
  status and a fresh pass. A mutant that ignores the check ID failed.
- Round 07 D1 in branch mode: `tests/cli.rs:14736-14775` checks the
  old save after a new check on the bad base, and a fresh pass on the
  fixed base. A mutant that ignores the check ID failed. The tests
  change the branch tip; the probe for `lead-2` keeps the wrong
  submodule checkout under the new tip.
- Main code and registry moves: `tests/cli.rs:14780-14983,15262-15308`
  checks the listed commits, gate status, finish after a fresh pass
  and the stop after a failed gate. A mutant that checks only the two
  ends of the commit range missed a reverted change and failed the
  test. No mutant for the printed text.
- Main refusals: `tests/cli.rs:15350-15392` checks changed diffs,
  untracked files and diverged HEAD. A mutant that accepts a forward
  move without checking the diff and untracked parts failed. The
  ancestry check did not change since the round 07 mutant.
- Branch base: `tests/cli.rs:14519-14663` checks registry and code
  moves, reuse of the saved base and a gitlink change. A mutant that
  keeps the old base failed. `loop/roles/closer-branch.md:12-21`
  uses commands with no Git hash to copy. No mutant for the role
  text or the checkout mismatch covered by the probe.
- Main gate inputs: `tests/cli.rs:14987-15259,15684-15723` checks
  late edits, raw bytes that Git can hide, and the accepted commit
  and registry history. A mutant that saves a pass without comparing
  the raw snapshot failed. The submodule probe also checks what
  happens when the gitlink and checkout differ.
- `accepted_on_main` is unchanged. `tests/cli.rs:15311-15346` still
  passes. Checking for a later revert of an accepted commit stays
  out of scope. No mutant for that point.
- `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check "$(git merge-base main HEAD)"`, and
  `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
  `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` passed with the default
  `TMPDIR`. Probes and mutants used fresh test repos or source
  copies. They are gone, and the issue worktree has the same six
  changed files.

## Not verified

None.
