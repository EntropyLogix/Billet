# Audit: B116, round 02 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `41f8118deda4df3b96e73f3a26732f8e8504c777`,
diff `f6e441f46651`, untracked `e69de29bb2d1`. `blt-loop status B116`
and `git status --short` showed the same code after the probes.

## Findings

### lead-1 (P1) An abort leaves a yes that can close a later rebase

- Where: `loop/bin/loop:2236-2245,2396-2425,2662-2681`.
- Problem: The saved yes names the old tip and the target commit, not
  the rebase that got the yes. It is cleared only if a close command sees
  the restored tip. A later fix can use the old yes and close.
- Reproduce: Save a yes with `--approve-conflict`, then run
  `git rebase --abort`. Without a close command at the restored tip
  or a new yes, run `git rebase main`, fix the conflicts, and finish
  the rebase. `--check-base` asked for the gates, `--gates-passed`
  saved the pass, and after `git merge --ff-only b1`,
  `--finish-conflict` closed the probe issue. `main:b.txt` had the
  second fix and the report said `Approval: the person said yes in the session.`
- Expected: An abort ends the yes even if no close command sees the
  restored tip. Without a fresh yes, the later rebase cannot save a
  gate pass or finish.

### lead-2 (P2) Git can apply a fix before the person's yes

- Where: `loop/roles/closer-branch.md:10-14,29-36`,
  `loop/bin/loop:2232`.
- Problem: The approved retry turns off `rerere` only for its first
  Git command. The first rebase and `git rebase --continue` use the
  user's Git settings and can apply and stage a saved fix without yes.
- Reproduce: Enable `rerere.enabled` and `rerere.autoupdate`, and
  save resolutions for two conflicts on a scratch branch. On the
  issue branch, the first `git rebase main` printed
  `Staged 'a.txt' using previous resolution.` before any yes. Abort,
  save a yes for the first fix, fix `a.txt`, and run
  `git rebase --continue`. Git stopped at the second conflict but also
  printed `Staged 'b.txt' using previous resolution.` The index held
  the cached fix and listed no unmerged paths.
- Expected: The closer stops at each conflict without Git applying or
  staging an old fix. It waits for a yes that covers that fix.

## Verified claims

- `tests/cli.rs:14893-14933`: without a saved yes, the abort restores
  the tip, finish refuses, and there is no report. A mutant that
  skipped the no-approval refusal failed this test.
- `tests/cli.rs:14937-15089`: a saved yes and pass allow finish after
  a fast-forward. The report records both ranges and the patch
  difference, stays the same on retry after main moves, and is in
  the registry commit. Both sides reach main; the worktree and branch
  are removed and the issue closes. A mutant that replaced the diff
  with a line of text failed this test.
- `tests/cli.rs:15093-15157`: the failed gate leaves no pass, and a
  check for the old tip cannot save a pass for a new tip. A mutant
  that allowed an empty saved pass failed this test.
- D1, `tests/cli.rs:15162-15211`: a tip on the side of a merge does not
  count, even when `git merge --ff-only` says `Already up to date.`
  The issue, worktree and branch stay; there is no report. A mutant
  that checked the approved base instead of the passed tip let finish
  succeed and failed the test. The retry in `tests/cli.rs:15006-15044`
  still passes.
- D2, `tests/cli.rs:15216-15278`: both stops refuse a gate check with
  rebase advice, leave the saved yes in place, and allow finish after
  both fixes and the gate pass. A mutant that only saw a rebase while
  the index had unmerged paths failed this test. The role text asks
  for a yes for each fix; the probe found the gap in `lead-2`.
- D2, `tests/cli.rs:15283-15315`: a close command at the restored tip
  clears the old yes and allows a fresh approved try. A mutant that
  did not clear it on `main` failed this test. The test does not
  cover a new rebase before that command; see `lead-1`.
- No `Contract notes` were due or listed in the handoff.
- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`,
  and `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
  `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each passed 13 unit and 337 CLI
  tests, including the closer tests.

## Not verified

- No live reply from a person was tested. The tests and probes use the
  commands that record the yes and the gate result.
