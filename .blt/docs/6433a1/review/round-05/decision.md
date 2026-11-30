# Decision: B34, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Main mode: prove that the audited commit is on main, never accept an empty change as proof

- Change: in main mode the base of the audited code is the recorded HEAD
  (`HEAD0`), so the `Change:` hash holds only the code that was not
  committed at the handoff. When the developer committed all the code
  before the handoff, `Change:` is the hash of an empty diff, and
  `accepted_on_main` accepts any commit after the base whose diff outside
  `.blt` is empty (for example a commit of another issue's registry). It
  never checks that `HEAD0` is on main. Today crew then says the accepted
  code is on main when it is not, and prints `blt close` (open issue) or
  lets a closed issue pass the point-8 check. In main mode, crew must count
  the code as on main only when both are true:
  (1) `HEAD0` is an ancestor of the current HEAD of the main checkout's
  branch; (2) if the accepted change is not empty, a commit after `HEAD0`
  on that branch gives the recorded change (as today). A commit with no
  code change is never proof of a non-empty change, and an empty change
  needs no commit (point (1) is the proof). When (1) fails, crew refuses
  before any step, with the refusal that is true for the case (open issue:
  the main branch no longer has the audited commit; closed issue: the
  point-8 refusal `closed_before_integration`).
- Where: crew/bin/crew `accepted_on_main`, `main_code`, `role_close` main
  mode (open and closed issue); tests/cli.rs.
- Done when: two tests with `Closer::new_with_committed_code(.., linked =
  false, .., committed = true)`:
  (a) `blt-crew close` (exit 0), then a commit of another file
  (`later.txt`) on main, then `blt-crew close` exits 0 with
  `Start: step 2 of 3`; running steps 2 and 3 ends with the issue closed
  and the registry committed (this was the wrong refusal "the accepted
  commit of B1 … is not on main");
  (b) `blt-crew close` (exit 0), then `git reset -q --keep HEAD~2` (both
  code commits leave main), then a commit of only the other issue's
  `.blt/open/*.md` file, then `blt-crew close` exits 2 with the full
  refusal and its `Next:` line, and `Closer::state` and the issue status do
  not change (today: exit 0, `Code:  the accepted change of round 01, on
  main (<registry commit>)`, `Start: step 2 of 3`).
  The mutant that drops check (1) fails (b). The mutant that restores
  today's `accepted_on_main` for main mode fails (a) or (b). All existing
  closer tests still pass.

### D2 (P2) Test the point-8 refusal for a closed issue in main mode without its code on main

- Change: add a test. The code already refuses; mutant M23
  (`main_code || true` in place of `main_code || closed_before_integration`
  for a closed issue in main mode) passes every test today.
- Where: tests/cli.rs.
- Done when: a test with `Closer::new` (not linked): `blt-crew close`,
  step 1 run, `git reset -q --keep HEAD~1`, a commit of `later.txt`,
  `blt close ID --reason TEXT`, then `blt-crew close` exits 2 with the full
  point-8 refusal and its `Next:` line, and `Closer::state` does not
  change. M23 fails this test.

### D3 (P3) Main mode: resume when other sessions committed on main before step 1 (decided by the person)

- Change: today, in main mode, when the accepted code is not yet committed
  (step 1 not done) and another session commits on main, crew refuses
  "the code of ID changed after the closer committed it: … has
  uncommitted changes outside .blt." This is not true: the closer
  committed nothing and the accepted code did not change. The person
  decided:
  - In main mode, after the first `blt-crew close` (the `Change:` line is
    recorded), the code is accepted when `HEAD0` is an ancestor of the
    main checkout's branch and the uncommitted changes in the files of the
    accepted change give the recorded `Change:`. Commits of other sessions
    on main do not block. The first run still needs the fingerprint of the
    handoff (contract point 2).
  - The closer's step-1 commit takes only the files of the accepted change
    (not `git add -A`). crew must know these files; record them where crew
    can read them on the next run (for example next to `Change:` in the
    handoff). Changes in other files are not the accepted work: they do
    not go into the commit and do not block the closer (also not the
    point-8 check of a closed issue in main mode, which today refuses on
    any uncommitted file outside `.blt`). crew/roles/closer-main.md step 1
    says this and gives the exact `git add` command for those files.
  - When the proof fails, crew refuses before any step with a true
    message that says what changed: the main branch was rewritten (the
    audited commit is not on it), or files of the accepted change were
    changed (committed or not) after the handoff. Each refusal has a
    `Next:` line with a real way on (a person restores the accepted code
    and runs `blt-crew close ID` again, or returns it with
    `blt rework ID --reason TEXT`). The message "changed after the closer
    committed it" is used only when the closer committed.
  - crew/README.md Role details describe this for main mode.
- Where: crew/bin/crew `handoff_code`, `main_code`, `role_close` main mode,
  the place where `Change:` is stored; crew/roles/closer-main.md step 1;
  crew/README.md; tests/cli.rs.
- Done when: tests with `Closer::new` (not linked):
  (a) `blt-crew close` (no step run), a commit of another session in
  another file (`later.txt`) on main, then `blt-crew close` exits 0 with
  `Start: step 1 of 3`; running steps 1–3 ends with the issue closed, the
  closer's code commit holding only the accepted files (`code.txt`,
  `new.txt`), and `later.txt` not in it;
  (b) `blt-crew close`, then a commit on main that changes `code.txt`
  (a file of the accepted change), then `blt-crew close` exits 2 with the
  full new refusal (it names the changed accepted files, not "after the
  closer committed it") and its `Next:` line, and `Closer::state` does not
  change;
  (c) `blt-crew close`, then an uncommitted new file of another session
  (not in the accepted change) in the main checkout, then `blt-crew close`
  exits 0 with `Start: step 1 of 3`, and after step 1 that file is still
  uncommitted.
  The mutant that restores `git add -A` in step 1 fails (a). The mutant
  that drops the check of the accepted files on main fails (b). All
  existing closer tests still pass, with their expected messages updated
  only where this change makes them true.

## Rejected points

| Point | Reason |
| --- | --- |
| P4: main mode, `git revert` of the closer's commit, then `blt-crew close` resumes | Follows the person's round-04 decision (later commits on main do not block the resume), as in branch mode after the branch is removed. No change. |
| P5: branch mode, worktree directory deleted before the merge | crew prints step 2; the step fails and the stop rule applies. Safe; the contract asks nothing more. No change. |

## Decided by the person

- lead-4 (main mode, a commit of another session on main before step 1):
  resume as after step 1 (recorded as D3). In main mode the code is
  accepted when the handoff's HEAD is an ancestor of main and the
  uncommitted changes in the files of the accepted change give the
  recorded `Change:`. Commits of other sessions on main do not block. The
  closer's commit takes only the files of the accepted change. When the
  proof fails, crew refuses with a true message (main rewritten, or files
  of the accepted change changed) and a useful `Next:`. Tests: another
  session's commit in another file → the closer commits and goes on; a
  commit in a file of the accepted change → refusal with the true message.

No other auditor report existed when the lead decided (`blt-crew status
B34` listed only the lead's report).

## Sources

- .blt/docs/6433a1/review/round-05/audit-lead.md (lead-1 … lead-4,
  mutants M1–M29, probes P1–P6)
- .blt/docs/6433a1/review/round-05/handoff.md
- .blt/docs/6433a1/review/round-04/decision.md
- `blt show B34` (contract points 1–8)
