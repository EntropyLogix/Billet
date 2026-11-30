# Audit: B34, round 04 (lead)

## Verdict

changes needed

## Code state

crew reports: matches the handoff (HEAD 7924c48dd1ae39d382cb25f4ae6eb7c4406186e0
diff dd8b5f91f577 untracked a9d9260afc3e). I audited the worktree
/config/workspace/Billet-b34 (branch b34-closer-role). Mutants and probes
ran in a copy under the main checkout's `tmp/` (without `.git`, after
`cargo clean -p billet` in the copy, so that the test binary reads the
copy's `crew/bin/crew` and not the shared worktree's), deleted afterwards.

## Findings

### lead-1 (P2) A deleted worktree directory counts as a removed worktree

- Where: crew/bin/crew `role_close`, branch mode:
  `start=5` and `[ -d "$WORKTREE" ] && start=4` (and `uncommitted` uses the
  same `[ -d "$WORKTREE" ]` test).
- Problem: contract point 7: "A step counts as done only when crew can
  prove it". crew counts step 4 (remove the worktree) as done when the
  directory does not exist. When a person deletes the directory (for
  example `rm -rf`), git still has the worktree registered. crew then
  prints only steps 5–7, and step 5 (`git branch -d b1`) fails with
  `error: cannot delete branch 'b1' used by worktree at ...`. The next
  `blt-crew close` prints step 5 again, so the closer cannot go on. Step 4
  itself would work: `git worktree remove PATH` on a missing directory
  exits 0 (git 2.43.0, probe P5).
- Reproduce: probe (a test with the `Closer` fixture, linked): `blt-crew
  close`, run steps 1–3, `rm -rf` the worktree directory, `blt-crew close`:
  exit 0, `Start: step 5 of 7 (the steps before it are done)`, steps 5, 6,
  7 printed; then `git branch -d b1` in the main checkout: exit 1, `cannot
  delete branch 'b1' used by worktree`.
- Expected: crew counts step 4 as done only when git no longer lists the
  recorded worktree (`git worktree list`), not when its directory is
  missing. With the directory missing and the worktree still listed, crew
  prints step 4, and step 4 works. A test covers this case.

### lead-2 (P3) No test protects the merge proof when main moved after the branch was removed

- Where: crew/bin/crew `accepted_on_main`, the loop over
  `git rev-list "$BASE..$MAIN_BRANCH"`; tests/cli.rs.
- Problem: contract point 7: after the branch is removed, crew counts the
  merge as done with proof that the accepted code is on main. The proof
  must also be found when main has new commits after the merge. The code
  does this (probe P1), but the mutant M18 (`git rev-list -n 1
  "$BASE..$MAIN_BRANCH"`: look only at the tip of main) survives every
  test. With M18, a closer that stopped after step 5, followed by any
  commit on main, is refused with "the accepted code of round 01 is not
  seen on main".
- Reproduce: apply M18 in a copy, `cargo test --locked --test cli crew`:
  23 of 23 pass. Probe P1 (real code): steps 1–5, a new commit on main,
  `blt-crew close`: exit 0, `Start: step 6 of 7`.
- Expected: a test with the branch removed after the merge and a later
  commit on main asserts `Start: step 6 of 7`; M18 fails it.

### lead-3 (P3) Main mode refuses unchanged code when main moved after the code commit

- Where: crew/bin/crew `role_close`, main mode: `check_code "$(cd "$MAIN" &&
  git rev-parse HEAD)"`; `check_code` looks only at the ancestors of HEAD.
- Problem: in main mode, when the closer stopped after step 1 (the code is
  committed) and any other commit is made on the branch of the main
  checkout, the next `blt-crew close` refuses "the code of B1 changed after
  the closer committed it: the commits of main are not the accepted change
  of round 01." The accepted code is unchanged and on main. Branch mode
  accepts the same situation (probe P1). Contract point 7: "The code check
  accepts code that has not changed since the round, also after the closer
  committed or merged it." The refusal is on the safe side and the case is
  rare (another commit in the main checkout between two closer runs).
- Reproduce: probe P2 (a test with the `Closer` fixture, not linked):
  `blt-crew close`, run step 1, commit a new file on main, `blt-crew close`:
  exit 2 with the message above and `Next: a person makes main the
  accepted change of round 01 again ...`.
- Expected: for the person to decide (see the decision): either crew finds
  the accepted change among the commits of main after the base, as in
  branch mode, or this refusal stays.

## Verified claims

Gates, run by me in /config/workspace/Billet-b34, each exit 0:

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked`: lib 11, cli 90, all pass.
- `cargo +1.89 test --locked`: lib 11, cli 90, all pass.

Previous decision (round 03), item by item:

- D1: done. tests/cli.rs:9325 is `c.refused("the commits of b1 are not the
  accepted change of round 01.");`; the clippy gate with `--all-targets`
  passes; the handoff names the README commands.
- D2: done. `role_close` sets `uncommitted` before the closed check and
  refuses a closed issue when `uncommitted = yes` or `merged = no`.
  `crew_closer_rejects_a_closed_issue_with_uncommitted_branch_code`
  (tests/cli.rs:9363) uses `refused_closed_unchanged` (full message with
  `Next:`, unchanged state). M11 (old order: closed check only
  `merged = no`) is killed by this test; M12 (refuse only when both) is
  killed by it and `crew_closer_rejects_a_closed_unmerged_issue`.
- D3: done. crew/README.md:203–211 states the point-8 rules and
  `blt reopen ID`; the sentence "only the registry step" is gone.
  crew/roles/closer-branch.md:3–6 says step 6 is also left out for a closed
  issue.
- D4: done. (a) `crew_closer_rejects_a_closed_issue_after_its_branch_was_removed`
  (9351); M13 (remove `[ "$STATUS" = closed ] && closed_before_integration`
  from the branch-missing path, the round-03 M8) is killed by it.
  (b) `crew_closer_rejects_a_closed_unmerged_issue` (9429) uses
  `refused_closed_unchanged`; `crew_closer_rejects_a_removed_branch_before_merge`
  (9332) asserts the full message with `Next:` and `c.state()` unchanged.
  `Closer::state` (tests/cli.rs:8817) holds HEAD of main, all branch tips,
  the worktree list, both statuses, the issue status and the handoff
  without `Change:`.
- D5: done by reading: `accepted_on_main` loops over
  `git rev-list "$BASE..$MAIN_BRANCH"`, which leaves out every ancestor of
  the base, so older commits are not read. I did not repeat the timing
  probe of the handoff. M17 (`limit=1` in `accepted_on_main`) is killed by
  `crew_closer_resumes_committed_branch_after_main_moves`; M14 ("branch
  missing → merged") is killed by two tests.

Mutants per contract point (each in the copy, `cargo test --locked --test cli crew`):

- Point 1: M1 (remove "Never push, unless the person tells you to.") killed
  by `crew_closer`.
- Point 2: M2 (no check of the accepted decision) killed by three tests;
  M3 (no fingerprint refusal) killed by `crew_review_loop`.
- Point 3: M4 ("you may run the repository's gates") and M5 (no
  `git rebase --abort` and stop) killed by `crew_closer`.
- Point 4: M6 (`git merge` without `--ff-only`) and M7 (no branch deletion)
  killed by ten tests each.
- Point 5: M8 (status `Next:` "a person closes it") killed by `crew_closer`
  and `crew_review_loop`.
- Point 6: M9 (no same-repository check) and M10 (no refusal outside git)
  killed by `crew_closer_refuses_a_registry_outside_the_repository`.
- Point 7: M14, M15 (`merged=yes` always), M16 (worktree always counted as
  removed), M17, M22 (registry always counted as committed), M23 (no
  ancestor check in `check_code`), M24 (uncommitted changes after the
  closer's commit accepted) all killed. M18 survived (lead-2). Behavior
  gap: lead-1.
- Point 8: M11, M12, M13, M19 (no skip of step 6), M20 (main mode: closed
  with uncommitted code not refused), M21 (closed main mode starts at
  step 2) all killed.

Other probes:

- P4: committed developer code, `blt-crew close` once, then rebase and
  `merge --ff-only` and `blt close` by hand: exit 0, `Start: step 4 of 7`.
  Then an extra untracked file in the worktree: exit 2, "the code of B1
  changed after the closer committed it: ... has uncommitted changes
  outside .blt." Both as the contract wants.

## Not verified

- D5 timing: the handoff's numbers (1000 older commits: 0.077 s) were not
  measured by me; the claim rests on the `BASE..` range in the code.
- A refusal with many commits on main after the base still reads all of
  them (the bound is the base, as D5 asked). Not measured.
