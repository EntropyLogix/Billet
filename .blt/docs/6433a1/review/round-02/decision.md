# Decision: B34, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Test the resume when the branch had commits at the handoff

- Change: add a test where the developer committed on the issue branch
  before the handoff (HEAD0 is not the base; at least two commits) and
  `main` moved after the handoff. Stop the closer after the rebase and
  after the merge, run `blt-crew close ID` again, and assert the resume
  (the printed start and the end state). This protects contract point 7.
  The code is correct today; only the test is missing.
- Where: tests/cli.rs (the `Closer` fixture can take an option for
  developer commits).
- Done when: the mutant that sets `limit=1` in `check_code` (crew/bin/crew)
  fails this test. Today it passes every test.

### D2 (P2) Test that the base of the accepted change must be on the main branch

- Change: add a test that, after the code commit, rebases the issue branch
  onto a commit that is not on the main branch (for example a side branch
  with one extra commit) and asserts the refusal "the commits of BRANCH are
  not the accepted change of round NN." and that nothing changed.
  This protects contract points 2 and 7: only the accepted code is merged.
- Where: tests/cli.rs `crew_closer`.
- Done when: the mutant that drops
  `(cd "$MAIN" && git merge-base --is-ancestor "$base" "$MAIN_BRANCH") &&`
  from `check_code` fails this test. Today it passes every test.

### D3 (P2) A missing branch is not proof of the merge (contract point 7)

- Change: today, when `refs/heads/BRANCH` is missing, crew assumes the
  merge was done ("merged into main; the worktree and the branch are
  removed", start 6) and does not check the code. Count the merge as done
  only with proof that the accepted code is on the main branch, for
  example a commit of the branch that crew recorded before the removal and
  that is an ancestor of the main branch. The proof must also exist when
  the closer ran steps 3, 4 and 5 without calling crew between them.
  Without proof, crew refuses before any step, with a message that the
  accepted code of round NN is not seen on the main branch and a `Next:`
  line for the person. Update crew/README.md: replace "After the worktree
  and the branch are removed, crew does not check the code again." with
  the new rule.
- Where: crew/bin/crew `role_close` (the branch where `tip` is empty, and
  wherever the proof is recorded); crew/roles/closer-branch.md if a step
  must change; crew/README.md Role details; tests/cli.rs.
- Done when: a test removes the worktree and deletes the branch
  (`git branch -D`) before the merge and asserts the full refusal and that
  nothing changed (HEAD of main, issue status, handoff apart from what crew
  records); a test removes them after the merge (all of steps 3–5 run
  without crew between them) and asserts the resume from step 6 and the end
  state. The mutant that restores "branch missing → merged" fails a test.

### D4 (P2) An issue that is already closed (contract point 8)

- Change: when the issue is closed and the code is proved to be on the main
  branch (branch mode: merged, by the rule of D3; main-checkout mode: the
  code is committed, no code changes outside `.blt`), `blt close` counts as
  done: crew does not print step 6 (branch mode) or step 2 (main mode), and
  prints the other steps that are not done. When the issue is closed and the
  code is not on the main branch (branch not merged, or in main-checkout
  mode uncommitted code outside `.blt`), crew refuses before any step: the
  issue was closed by hand before integration, and a person reopens it
  (`blt reopen ID`) or integrates it by hand. The closer never integrates
  the code of a closed issue. Today crew prints step 6 again for a closed,
  unmerged issue; `blt close` then fails with "issue B1 is already closed",
  so the closer stops on every run. In main-checkout mode today a closed
  issue starts at step 3 without a code check.
- Where: crew/bin/crew `role_close` and the awk step filter;
  crew/roles/closer.md or the step files if their text says that only
  earlier steps are left out; crew/README.md Role details; tests/cli.rs.
- Done when: tests cover, in branch mode, a closed issue with the branch
  merged but the worktree and the branch not yet removed (steps 4, 5, 7
  printed, step 6 not printed; the printed steps run to the end state), and
  a closed issue with the branch not merged (full refusal, nothing
  changed); in main-checkout mode, a closed issue with uncommitted code
  (refusal). Mutants fail a test: step 6 printed for a closed issue; a
  closed, unmerged issue accepted.

### D5 (P3) Test the refusal for a closed issue whose last decision is not accepted

- Change: add a test for the refusal "ID is closed, and the last decision
  (round NN) is not accepted: VERDICT."
- Where: tests/cli.rs.
- Done when: the mutant that removes this `refuse` line from `role_close`
  fails a test. Today it passes every test.

## Rejected points

| Point | Reason |
| --- | --- |
| A rebase that changes the `-U0` lines of the change is refused | Not verified; refusing is the safe side. No change. |
| BLT_DIR naming a registry in another repository after the worktree is removed | Not verified; it needs BLT_DIR changed between two runs, which the closer never does. No change. |

## Decided by the person

- lead-3: fix in B34. A missing branch is not proof of the merge; crew
  counts the merge as done only when it can prove it (for example, a commit
  of the branch recorded before its removal is an ancestor of main);
  without proof it refuses and says that the accepted code is not seen on
  main. Tests: branch deleted before the merge → refusal; deleted after the
  merge → correct resume. Fix the README text. Contract point 7 was
  extended (D3).
- lead-4: fix in B34. A closed issue with the merge proved → step 6 is
  skipped as done and the closer continues. A closed issue whose code is not
  on main → crew refuses before any step: the issue was closed by hand
  before integration, reopen it (`blt reopen`) or integrate by hand; the
  closer does not merge the code of a closed issue. Tests for both cases.
  New contract point 8 (D4). The lead applied the same rule to
  main-checkout mode (uncommitted code is not on main).
- The lead wrote both into the description of B34 with `blt update` on the
  person's instruction ("Uzupełnij kontrakt").
- B30 is being closed on `main` at the same time. This is not a change for
  this round, but `main` will move: the closer of B34 will rebase onto a
  new base and may meet conflicts in crew/README.md and status/flow (see
  the note of 2026-11-30 10:38). On a conflict the closer stops by its
  rules.

## Sources

- .blt/docs/6433a1/review/round-02/audit-lead.md (lead-1 … lead-5, the
  mutants M1–M21 and the probes)
- .blt/docs/6433a1/review/round-02/handoff.md
- `blt show B34` (contract points 1–8)
