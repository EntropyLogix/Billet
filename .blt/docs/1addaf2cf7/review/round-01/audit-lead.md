# Audit: B116, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `e801d386934dd53973c670ea1e064a3b7e2cc282`,
diff `2de97c6d90b0`, untracked `e69de29bb2d1`. `blt-loop status B116`
and `git status --short` showed the same code before and after the probes.

## Findings

### lead-1 (P1) Finish can report and close on a different merge

- Where: `loop/bin/loop:2436-2447`, `loop/bin/loop:2372-2382`.
- Problem: Any parent path from main to the passed tip counts as a merge.
  The report uses the tested tip even if a merge commit put a different
  fix on main.
- Reproduce: Resolve a real conflict, pass the gates on the branch, and
  save the pass. Advance main with a change to the same file. Merge the
  branch with `git merge --no-ff` and put different text in that file
  when fixing the merge conflict. Now `git merge --ff-only branch`
  says `Already up to date`. In the probe, `--finish-conflict` closed
  the issue. `main:a.txt` held `different merge resolution`, but
  `conflict-fix.diff` showed `from issue` from the tested tip instead.
- Expected: Refuse before writing the report or doing any finish step
  if the passed tip is only on a side of a merge into the target branch.

### lead-2 (P2) No approved path after a second conflict

- Where: `loop/roles/closer-branch.md:29-39`,
  `loop/roles/closer.md:24-34`, `loop/bin/loop:2612-2614,2657-2667`.
- Problem: The steps cover one conflict. If `git rebase --continue`
  stops at another, the stop rule has no path to go on with the
  person's yes. After an abort, the saved approval also blocks a
  new try and points to a rebase that no longer exists.
- Reproduce: Put two accepted commits on the issue branch and make
  main conflict with both, in two files. Abort the first attempt,
  run `--approve-conflict`, fix the first file, and run
  `git rebase --continue`. In the probe this stopped with `b.txt`
  unmerged. `--check-base` told the closer to check out the issue
  branch. After `git rebase --abort`, `--approve-conflict` refused:
  `a conflict fix of B1 is in progress`.
- Expected: Stop at a new conflict. With the person's yes for that
  fix, let the closer go on with the same rebase. Run the gates only
  after the last conflict is fixed. If the rebase was aborted, do
  not treat the saved approval as a rebase in progress.

## Verified claims

- `tests/cli.rs:14893-14933`: without yes, the abort restores the tip
  and conflict finish refuses. A probe also found that conflict finish
  refuses without an approval even after a normal fast-forward. No
  mutant for these points: the probe checks the refusal and no writes.
- `tests/cli.rs:14945-14982,15072-15079`: a real conflict saves approval,
  plain close and finish refuse the changed code, and main gets both
  lines on the normal success path. A probe with a failing pre-rebase
  hook found no approval on a Git failure with no conflict. The role
  text requires yes and asks the closer to keep both sides.
- `tests/cli.rs:14985-15008,15101-15145`: a new check asks for the gates;
  finish refuses with no pass or before the merge; an old check cannot
  save a pass for a new tip. The test stopped a mutant that skipped
  the saved-pass check and one that accepted a check for an old tip.
  A probe saved a real pass, started a second check, ran a failed gate,
  and found that finish refused.
- `tests/cli.rs:15010-15079`: the report is stable on retry, has the two
  ranges and patch difference, leaves out an unrelated file, and is
  in the registry commit. The worktree and branch are removed and the
  issue closes. The test stopped a mutant that skipped the report.
  Integration proof is safe only on the tested path; see `lead-1`.
- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`,
  and `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
  `cargo test --locked --quiet --test cli loop_closer` passed 66 tests.
  Both `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` passed 13 unit and 334 CLI tests.

## Not verified

- A live closer session with a person's reply was not run. The role
  text gives the yes rule. The tests and probes use the commands that
  state the yes and gate result, not the person's reply.
