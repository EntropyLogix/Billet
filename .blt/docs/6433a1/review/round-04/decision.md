# Decision: B34, round 04

## Verdict

changes needed

## Changes

### D1 (P2) Count the worktree as removed only when git no longer lists it (contract point 7)

- Change: in branch mode, crew counts step 4 (remove the worktree) as done
  when the recorded worktree directory does not exist. When a person
  deleted the directory by hand (`rm -rf`), git still lists the worktree:
  crew prints only steps 5–7, step 5 `git branch -d BRANCH` fails with
  "cannot delete branch ... used by worktree", and every new
  `blt-crew close` prints step 5 again. A step counts as done only when
  crew can prove it: step 4 is done only when `git worktree list` (in the
  main checkout) no longer lists the recorded worktree path. When the
  directory is missing but git still lists the worktree, crew prints
  step 4 (`git worktree remove PATH` exits 0 on a missing directory with
  git 2.43.0). Keep the other uses of the missing directory correct (the
  `uncommitted` check and `check_code` must not read a missing directory).
- Where: crew/bin/crew `role_close`, branch mode (`start=5`,
  `[ -d "$WORKTREE" ] && start=4`); tests/cli.rs.
- Done when: a test with the `Closer` fixture (linked): `blt-crew close`,
  steps 1–3 run, the worktree directory deleted with `fs::remove_dir_all`,
  then `blt-crew close` prints `Start: step 4 of 7`; running the printed
  steps 4, 5, 6, 7 ends with the issue closed, the branch deleted, and no
  worktree listed. The mutant that restores the directory test
  (`[ -d "$WORKTREE" ]` as proof of step 4) fails this test.

### D2 (P3) Test the merge proof when main moved after the branch was removed

- Change: add a test: `blt-crew close`, steps 1–5 run (the branch is merged
  and removed), then a new commit on main, then `blt-crew close` prints
  `Start: step 6 of 7`. The code already does this; the test is missing.
- Where: tests/cli.rs.
- Done when: the test passes, and the mutant
  `git rev-list -n 1 "$BASE..$MAIN_BRANCH"` in `accepted_on_main` (look
  only at the tip of main) fails it. Today this mutant passes every test.

### D3 (P3) Main mode: resume when main moved after the closer's code commit (decided by the person)

- Change: in main mode, when the closer stopped after step 1 (the code is
  committed on the main checkout's branch) and other commits were made on
  that branch afterwards, the next `blt-crew close` refuses today ("the
  code of ID changed after the closer committed it: the commits of main
  are not the accepted change of round NN."). The person decided: step 1
  counts as done when the closer's commit of the accepted change is an
  ancestor of the current HEAD of the main checkout's branch, the same
  proof as in branch mode after the branch is removed (a commit after the
  base whose change is the recorded `Change:`). Later commits of other
  sessions do not block the resume. When the closer's commit is not on
  main (and the worktree is not the code of the handoff), crew refuses
  before any step with a message that says the accepted commit (the
  accepted code of round NN) is not on the main branch. The README Role
  details describe this for main mode.
- Where: crew/bin/crew `role_close` main mode (`check_code "$(cd "$MAIN"
  && git rev-parse HEAD)"`, open and closed issue), `check_code` or
  `accepted_on_main`; crew/README.md Role details; tests/cli.rs.
- Done when: two tests with the `Closer` fixture, not linked:
  (a) `blt-crew close`, step 1 run, a commit of another file on main,
  `blt-crew close` exits 0 with `Start: step 2 of 3`, and running steps 2
  and 3 ends with the issue closed and the registry committed;
  (b) `blt-crew close`, step 1 run, then `git reset --hard HEAD~1` and a
  commit of another file (the closer's commit is no longer on main),
  `blt-crew close` exits 2 with the full new refusal and its `Next:` line,
  and HEAD of main and the issue status do not change. The mutant that
  restores the search over the ancestors of HEAD only (today's
  `check_code` on the HEAD of main) fails test (a). All existing closer
  tests still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| D5 timing not measured again by the lead | The `BASE..` range leaves out every ancestor of the base by git's definition; the criterion of round 03 D5 is met by the code. No change. |
| A refusal still reads all commits on main after the base | Round 03 D5 bounded the search at the base, as asked. No change. |

## Decided by the person

- lead-3 (main mode, main moved after the closer's code commit): fix in
  B34. Step 1 counts as done when the closer's commit is an ancestor of the
  current main, the same proof as in branch mode; later commits of other
  sessions do not block the resume; without the commit on main crew
  refuses and says the accepted commit is not on main. Tests: another
  commit on main after step 1 → resume passes; the closer's commit removed
  from main → refusal. (Recorded as D3.)

No other auditor report existed when the lead decided (`blt-crew status
B34` listed only the lead's report).

## Sources

- .blt/docs/6433a1/review/round-04/audit-lead.md (lead-1 … lead-3, mutants
  M1–M24, probes P1–P5)
- .blt/docs/6433a1/review/round-04/handoff.md
- .blt/docs/6433a1/review/round-03/decision.md
- `blt show B34` (contract points 1–8)
