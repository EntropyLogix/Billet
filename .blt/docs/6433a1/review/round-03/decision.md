# Decision: B34, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Make the clippy gate pass

- Change: tests/cli.rs:9277 uses `format!` with a plain string literal
  (`c.refused(&format!("the commits of b1 are not the accepted change of round 01."))`);
  `clippy::useless_format` fails the gate. Remove the useless `format!`.
  In the handoff, list the gates with the exact commands of README.md
  "Development" (`cargo clippy --locked --all-targets -- -D warnings`, not
  `cargo clippy -- -D warnings`, which does not check tests).
- Where: tests/cli.rs:9277; the next handoff, "Checks run".
- Done when: `cargo fmt --all -- --check`,
  `cargo test --locked --lib --test cli`, `cargo +1.89 test --locked` and
  `cargo clippy --locked --all-targets -- -D warnings` all exit 0.

### D2 (P2) Never integrate the code of a closed issue that has uncommitted code (contract point 8)

- Change: today, in branch mode, a closed issue counts as "merged" when the
  branch tip is an ancestor of the main branch. When the developer did not
  commit (the tip is the base, which is on main) and a person closed the
  issue before integration, crew prints steps 1, 2, 3, 4, 5, 7 and the
  closer commits, rebases and merges the code of a closed issue. A closed
  issue whose worktree has code changes outside `.blt` has accepted code
  that is not on the main branch: crew must refuse it before any step with
  the point-8 refusal (`closed_before_integration`), whatever the tip is.
- Where: crew/bin/crew `role_close`, branch mode, the block after
  `check_code "$tip"` (the order of the closed check and the
  `dirty "$WORKTREE"` check); tests/cli.rs.
- Done when: a test with the `Closer` fixture (linked, no developer
  commits), `blt close ID` by hand right after the accepted round, then
  `blt-crew close ID`: exit 2, the full point-8 refusal with its `Next:`
  line, and HEAD of main, the branch tip, the worktree status and the issue
  status unchanged. Today this run prints `Start: step 1 of 7`. A mutant
  that restores the current order (dirty worktree checked only after the
  closed+unmerged check) fails the test.

### D3 (P3) Describe contract point 8 in the README and the step text

- Change: crew/README.md Role details: remove "A closed issue whose
  registry files are not committed gets only the registry step." and state
  the point-8 rules: for a closed issue whose code is proved to be on the
  main branch, `blt close` counts as done and the other steps that are not
  done are printed; for a closed issue whose code is not on the main
  branch, crew refuses before any step, and a person reopens it
  (`blt reopen ID`) or integrates the code by hand. In
  crew/roles/closer-branch.md, the first paragraph must not say that only
  the steps before the first one not done are left out (for a closed issue
  step 6 is left out in the middle).
- Where: crew/README.md Role details; crew/roles/closer-branch.md.
- Done when: the texts say the above; `grep -n 'reopen' crew/README.md`
  finds the rule; existing tests that check README or step text still pass.

### D4 (P3) Test the point-8 refusal after a removed branch, and check that refusals change nothing

- Change: (a) add a test: a closed issue whose worktree and branch were
  removed without a merge (`git worktree remove`, `git branch -D`), then
  `blt-crew close ID` gives the full point-8 refusal ("ID is closed, and its
  accepted code is not on main. ..." and its `Next:` line), not the
  general "not seen on main" refusal. (b) In
  `crew_closer_rejects_a_closed_unmerged_issue` and
  `crew_closer_rejects_a_removed_branch_before_merge`, assert the full
  refusal with its `Next:` line, and that HEAD of main, the issue status and
  the handoff (apart from the `Change:` line) did not change.
- Where: tests/cli.rs (tests at 9286 and 9357, and a new test).
- Done when: the mutant that removes
  `[ "$STATUS" = closed ] && closed_before_integration` from the
  branch-missing path of `role_close` fails a test. Today it passes every
  test.

### D5 (P3) Bound the search for the merge proof

- Change: `accepted_on_main` walks `git rev-list "$MAIN_BRANCH"`, the whole
  history, with at least two `git diff-tree` runs per commit. In the
  refusal case it reads every commit: 1000 commits on main took 23.5 s.
  Commits before the base of the audited code cannot hold the accepted
  change; read only commits that can.
- Where: crew/bin/crew `accepted_on_main`.
- Done when: the run time of the refusal case does not grow with commits
  older than the audited base (for example, 1000 commits on main before the
  issue's base add no measurable time); all closer tests pass, and the
  mutants of round 02 D3 (branch missing → merged; `limit=1` in
  `accepted_on_main`) still fail tests.

## Rejected points

| Point | Reason |
| --- | --- |
| Main mode: issue closed and code committed by hand before crew ever ran (no `Change:` line) is refused with a `Next:` that proposes `blt rework` | Not verified as a contract violation: without a `Change:` line crew cannot prove the code; refusing is the safe side, and the closer never makes this state. No change. |
| D1 test does not stop between the merge and the removal | M1 (`limit=1` in `check_code`), the acceptance criterion of round 02 D1, is killed by this test and three others. No change. |

## Decided by the person

No point needed the person's decision in this round. No other auditor
report existed when the lead decided (`blt-crew status B34` listed only the
lead's report).

## Sources

- .blt/docs/6433a1/review/round-03/audit-lead.md (lead-1 … lead-5, the
  mutants M1–M17 and the probes)
- .blt/docs/6433a1/review/round-03/handoff.md
- .blt/docs/6433a1/review/round-02/decision.md
- `blt show B34` (contract points 1–8)
