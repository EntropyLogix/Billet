# Audit: B116, round 11 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD 41f8118deda4df3b96e73f3a26732f8e8504c777
diff db1ee7616eea untracked e69de29bb2d1`. I read the diff from
`git merge-base main HEAD` in `/config/workspace/Billet-b116`. The
probe and mutants ran in new directories under `tmp/`. Afterward
`git status --short` still showed the same five changed files in
the issue worktree.

## Findings

### lead-1 (P1) A gitlink stop after the first conflict is not saved

- Where: `loop/roles/closer-branch.md:36-46`;
  `loop/bin/loop:2834-2848,2626-2634,2894-2897`.
- Problem: The role checks the unmerged index at each stop, but
  tells the closer to hand off a gitlink without saving the stop.
  The tool saves it only if a close command sees that unmerged
  index. Once the person ends the rebase, the tool checks two
  net diffs. Neither shows a gitlink if it ends at the same
  commit. Plain `--finish` then sends the person to
  `--finish-conflict` in `Next:` instead of giving them the case.
- Reproduce: In a test repo, start with `code.txt` and a gitlink
  named `module`. On the issue branch, change the text, move the
  gitlink in the next commit, then move it back. On main, change
  the text and move the gitlink to a third commit. Approve the
  text conflict with the printed key and keep both lines.
  `git -c rerere.enabled=false rebase --continue` stops at
  `Merge conflict in module`, with `160000` entries in
  `git ls-files --unmerged`. Follow the role: hand the case to
  the person without a close command. By hand, keep the link
  from main with `git rebase --skip` at each gitlink stop.
  With no gitlink in either net diff, `--check-base` asks for
  gates and `--gates-passed` saves the pass. After a fast-forward,
  plain `--finish` points to `--finish-conflict`. That command
  exits 0, writes `conflict-fix.diff`, removes the worktree and
  branch, and closes the issue.
- Expected: A gitlink stop at any point in the approved rebase
  stays in force after the person ends it. Both finish forms
  give the case to the person in `Next:`, without a report,
  worktree removal, branch removal, or issue close. This is
  the stop from round 10 D1, not automatic support for gitlinks.

## Verified claims

- Round 10 D1: `tests/cli.rs:15160-15351` checks a gitlink at
  the first stop, a net gitlink change in the accepted patch
  with Git set to hide it, and a gitlink added by the fix.
  Both finish forms refuse and keep the worktree, branch, and
  issue (`14926-14944`). The tests caught mutants that missed
  the unmerged mode, skipped the accepted or fixed range check,
  or did not keep the stop. A later conflict is not covered
  by those tests. The two-stop test at `15477-15574` uses
  only text. See `lead-1` for the probe.
- No yes: `tests/cli.rs:14948-14993` checks that the first stop
  restores the tip and clean worktree, saves no yes, and does
  not finish. It caught a mutant that saved approval state
  at that stop. `loop/roles/closer.md:16-29` and
  `loop/roles/closer-branch.md:31-48` require a yes in the same
  session and keeping both sides where possible. No mutant
  for role text.
- Yes and pass: `tests/cli.rs:14997-15156` checks that finish
  needs a pass and a merge, keeps both text changes, commits
  the report on main, removes the worktree and branch, and
  closes the issue. It caught a mutant that wrote a fixed
  message instead of the patch difference.
- Failed or stale gate: `tests/cli.rs:15355-15417` checks that
  the failed gate leaves the pass blank, that a save for an
  old tip refuses, and that the issue and refs do not change.
  It caught a mutant that used the approval in place of the
  gate pass.
- Round 08 D1: `tests/cli.rs:15714-15855,15962-16008` checks
  that ignored bytes, refs, the index, and the reflog are kept
  at the first rebase and retry. The main-only history case
  still reaches the conflict and saves the matching yes.
  Both gitlink path tests caught a mutant that let Git hide
  gitlinks in the path check. The other ignored-path tests
  did not change this round; no new mutant for those cases.
- `sh -n loop/bin/loop`, `git diff --check`,
  `cargo fmt --all -- --check`, and
  `cargo clippy --locked --all-targets --quiet -- -D warnings`
  passed. `cargo test --locked --quiet --test cli loop_closer`
  passed all 83 tests. `cargo test --locked --quiet --lib
  --test cli` and `cargo +1.89 test --locked --quiet` each
  passed 13 library and 351 CLI tests.
- The role listed no `Contract notes:` IDs. The handoff names
  the person's gitlink scope decision. Its claim that a stop
  stays in force for the round holds for the three test cases,
  not for `lead-1`.

## Not verified

- A live closer session with a person. The tests and probe
  run the commands, not a live exchange.
