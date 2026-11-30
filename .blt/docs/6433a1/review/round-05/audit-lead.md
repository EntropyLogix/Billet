# Audit: B34, round 05 (lead)

## Verdict

changes needed

## Code state

crew reports: matches the handoff (HEAD 7924c48dd1ae39d382cb25f4ae6eb7c4406186e0
diff 7c9ef9113e96 untracked a9d9260afc3e). I audited the worktree
/config/workspace/Billet-b34 (branch b34-closer-role). Mutants and probes
ran in a copy under the main checkout's `tmp/` (without `.git`, after
`cargo clean -p billet` in the copy, so that the test binary reads the
copy's `crew/bin/crew`), deleted afterwards. Probes are tests appended to
the copy's tests/cli.rs that use the `Closer` fixture and print the crew
output.

## Findings

### lead-1 (P1) Main mode: a commit that changes only `.blt` counts as the accepted code

- Where: crew/bin/crew `accepted_on_main` and `main_code`, used by
  `role_close` in main mode (open issue and closed issue).
- Problem: in main mode the base of the audited code is the recorded HEAD
  (`BASE` = merge-base of `HEAD0` and main = `HEAD0`). So the `Change:` hash
  holds only the code that was not committed at the handoff. When the
  developer committed all the code before the handoff, `Change:` is the
  hash of an empty diff (`e69de29…`). `accepted_on_main` then accepts any
  commit after the base whose diff outside `.blt` is empty, for example a
  commit of another issue's registry files. It does not check that the
  audited commit `HEAD0` is on main. crew then says the accepted code is on
  main when it is not, and prints `blt close`. Contract point 7: "A step
  counts as done only when crew can prove it"; point 8: the closer never
  closes an issue whose code is not on main. The same false proof lets a
  closed issue in main mode pass the point-8 check.
- Reproduce: probe P2: `Closer::new_with_committed_code(.., linked =
  false, .., committed = true)`; `blt-crew close` (exit 0, Change stored);
  `git reset -q --keep HEAD~2` in main (the two code commits leave main,
  `code.txt` is `a` again); commit only the other issue's `.blt/open/*.md`
  file; `blt-crew close`: exit 0, `Code:  the accepted change of round 01,
  on main (bcdb11a)` (bcdb11a is the registry commit), `Start: step 2 of 3`,
  step 2 `blt close` printed.
- Expected: in main mode crew counts the code as on main only when the
  audited commit (`HEAD0`) is an ancestor of main and, if the handoff had
  uncommitted code, a commit after `HEAD0` gives the recorded change. A
  commit with no code change is never proof of a non-empty accepted code.
  In the probe above crew refuses before any step (open issue: the refusal
  "the accepted commit … is not on main"; closed issue: the point-8
  refusal).

### lead-2 (P2) Main mode: code committed before the handoff is refused after main moved

- Where: crew/bin/crew `main_code` / `accepted_on_main`, `role_close` main
  mode, open issue (and the closed issue, same cause).
- Problem: round-04 decision D3 (the person's decision): later commits of
  other sessions do not block the resume in main mode. When the developer
  committed the code before the handoff, there is no closer commit, and
  `Change:` is empty (see lead-1). After any commit with code on main,
  crew refuses "the accepted commit of B1 … is not on main", although
  `HEAD0` (the audited code) is an ancestor of main and the code is
  unchanged. Contract point 7: "The code check accepts code that has not
  changed since the round".
- Reproduce: probe P1: `Closer::new_with_committed_code(.., linked =
  false, .., committed = true)`; `blt-crew close`: exit 0, `Start: step 2 of
  3`; commit `later.txt` on main; `blt-crew close`: exit 2,
  `blt-crew: the accepted commit of B1 (the accepted code of round 01) is
  not on main.`
- Expected: exit 0, `Start: step 2 of 3`, as with a closer commit
  (`crew_closer_resumes_main_code_after_main_moved`).

### lead-3 (P2) No test protects the point-8 refusal for a closed issue in main mode without its code on main

- Where: crew/bin/crew `role_close` main mode, closed issue:
  `main_code || closed_before_integration`; tests/cli.rs.
- Problem: mutant M23 (`main_code || true`) passes every test. With M23,
  a closed issue in main mode whose accepted commit left main gets
  `Code:  committed on main; B1 is closed` and `Start: step 3 of 3`, so the
  closer commits the registry of an issue whose code is not on main.
  Contract point 8: crew refuses before any step.
- Reproduce: probe P6: `Closer::new` (not linked), `blt-crew close`, step 1
  run, `git reset -q --keep HEAD~1`, commit `later.txt`, `blt close B1
  --reason "by hand"`, `blt-crew close`. Real code: exit 2 with the point-8
  refusal (correct). With M23: exit 0, `Start: step 3 of 3`.
  `cargo test --locked --test cli crew` with M23: 27 passed, 0 failed.
- Expected: a test with this setup asserts exit 2, the full point-8
  refusal with its `Next:` line, and unchanged state; M23 fails it.

### lead-4 (P3) Main mode: a commit on main before step 1 gives a refusal that says the closer committed

- Where: crew/bin/crew `handoff_code` → `changed_refusal`, main mode.
- Problem: in main mode, when the accepted code is still not committed
  (step 1 not done) and another session commits a file on main, crew
  refuses "the code of B1 changed after the closer committed it: … has
  uncommitted changes outside .blt." The closer did not commit anything,
  and the accepted code did not change. The refusal is on the safe side;
  the message is not true.
- Reproduce: probe P3: `Closer::new` (not linked), `blt-crew close` (no
  step run), commit `later.txt` on main, `blt-crew close`: exit 2 with the
  message above and `Next: a person makes main the accepted change of
  round 01 again …`.
- Expected: for the person (see the decision).

## Verified claims

Gates, run by me in /config/workspace/Billet-b34, each exit 0:

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked`: lib 11, cli 94, all pass.
- `cargo +1.89 test --locked`: lib 11, cli 94, all pass.

Previous decision (round 04), item by item:

- D1: done. `worktree_listed` reads `git worktree list --porcelain` in the
  main checkout; branch mode uses `worktree_listed && start=4`.
  `crew_closer_removes_a_worktree_whose_directory_was_deleted`
  (tests/cli.rs:9394) asserts `Start: step 4 of 7`, steps 4–7, the issue
  closed, the branch gone, only the main checkout listed. M11 (the
  directory test as proof) fails this test.
- D2: done. `crew_closer_resumes_after_removed_branch_when_main_moved`
  (tests/cli.rs:9429); M13 (`rev-list -n 1`) fails it and
  `crew_closer_resumes_main_code_after_main_moved`.
- D3: done for a closer commit. Test (a)
  `crew_closer_resumes_main_code_after_main_moved` (9451) and test (b)
  `crew_closer_rejects_main_code_whose_commit_left_main` (9489, full
  refusal with `Next:`, `c.state()` unchanged, status `review`). M18
  (`check_code` on HEAD of main) fails (a); M19 (no refusal) fails (b).
  `git reset --keep` in (b) instead of `--hard`: reasonable, the handoff
  explains it. README 221–228 describes main mode and the D1 rule. Not
  done for code committed by the developer before the handoff: lead-1,
  lead-2.

Mutants per contract point (each in the copy, `cargo test --locked --test
cli crew`, 27 tests):

- Point 1: M1 ("Never push, unless the person tells you to." replaced)
  killed by `crew_closer`.
- Point 2: M2 (no check of the accepted decision) killed by 3 tests; M3 (no
  "not the code of the last handoff" refusal) killed by `crew_review_loop`.
- Point 3: M4 (no gates after a moved base) and M5 (no
  `git rebase --abort` and stop) killed by `crew_closer`.
- Point 4: M6 (`git merge --no-edit` in place of `--ff-only`) and M7 (no
  branch deletion) killed by 12 tests each.
- Point 5: M8 (status `Next:` is not the closer) killed by `crew_closer`
  and `crew_review_loop`.
- Point 6: M9 (no same-repository check) and M10 (no refusal outside git)
  killed by `crew_closer_refuses_a_registry_outside_the_repository`.
- Point 7: M11, M12 (worktree never listed), M13, M14 (`merged=yes`
  always), M15 (registry always committed), M16 (`accepted_on_main` always
  true), M17 (no uncommitted-changes refusal), M18, M19, M20 (main mode
  dirty not counted), M21 (any change accepted in `check_code`), M28 (no
  ancestor check in `check_code`), M29 (no `store_change`): all killed.
  Behavior gaps: lead-1, lead-2.
- Point 8: M22 (branch removed, closed issue not refused), M24 (main mode,
  closed with uncommitted code not refused), M25 (no skip of step 6), M26
  (closed and unmerged not refused), M27 (closed with uncommitted branch
  code not refused): all killed. M23 survived: lead-3.

Other probes:

- P4: main mode, step 1 run, then `git revert HEAD` on main: crew finds the
  closer's commit on main and prints steps 2–3. This follows the person's
  round-04 decision (later commits on main do not block the resume), the
  same as branch mode after the branch is removed. No finding.
- P5: branch mode, step 1 run, then the worktree directory deleted: crew
  prints step 2 (`git rebase` in the missing directory); the step fails
  and the stop rule applies. Safe; the contract asks nothing more.

## Not verified

- Paths with symbolic links: `worktree_listed` compares the handoff's
  `Worktree:` text with the paths of `git worktree list`. Both come from
  `pwd -P` / git's real path in the cases I read; a handoff written by
  hand with another spelling of the path would make step 4 look done. A
  probe with a hand-edited `Worktree:` line would confirm it.
