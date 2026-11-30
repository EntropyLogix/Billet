# Decision: B34, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Registry commit where the registry is; refuse a registry outside the repository

- Change: the registry commit in both modes must stage exactly the
  issue's files (`.blt/*/KEY.md` and the docs directory) wherever the
  registry is inside the main checkout's repository, also in a
  subdirectory, with BLT_DIR and without it. Today the command runs
  `cd MAIN` with paths relative to ROOT, and fails when ROOT is not MAIN.
  When the registry's directory is not in the main checkout's repository
  (also when it is not in git), `blt-crew close ID` refuses before any
  step. The message gives the registry's path, says whether it comes from
  BLT_DIR, and says that the issue must be closed by hand. This is
  contract point 6.
- Where: crew/bin/crew `role_close`; crew/roles/closer-branch.md step 6;
  crew/roles/closer-main.md step 3; crew/README.md Role details; tests/cli.rs.
- Done when: tests run the printed commands for a registry in a
  subdirectory of the main checkout, in branch mode and in main-checkout
  mode, without BLT_DIR and with BLT_DIR naming that registry, and assert
  that the last commit holds only the issue's files and the issue is
  closed on the target branch. A test asserts the full refusal (path,
  BLT_DIR yes/no, "close by hand") for a registry outside the repository
  and for a registry not in git, and that nothing changed. A mutant that
  runs the registry commit in MAIN with ROOT-relative paths fails a test.

### D2 (P2) Resume after a stopped closer

- Change: when the closer stopped, a new `blt-crew close ID` continues from
  the first step that is not done and does not repeat steps that are done:
  code committed, branch rebased, branch already in the target branch,
  worktree and branch removed, issue closed, registry committed. The code
  check accepts code that has not changed since the round, also after the
  closer committed it, rebased it, or merged it; any other change to the
  code is still refused. A closed issue whose registry commit is not done
  is not refused as "closed" when that is the step left. This is contract
  point 7; contract point 2 now refers to it. Replace the refusal's
  `Next: restore the code of round NN ...` where it is wrong after a
  stopped closer.
- Where: crew/bin/crew (`role_close`, the code check), crew/roles/closer*.md,
  crew/README.md Role details, tests/cli.rs.
- Done when: for each step of each mode, a test stops the closer after that
  step (runs the printed steps up to it), runs `blt-crew close ID` again,
  asserts that the printed steps start at the next step (and do not name
  the done ones), runs them, and asserts the end state: one code commit,
  one registry commit, issue closed, worktree and branch removed (branch
  mode). A test asserts that a code change after the code commit (or after
  the merge) is still refused. Mutants that make the resume start at step
  1, or that accept any code after a commit, fail a test.

### D3 (P2) Tests for the stop rule (contract point 3)

- Change: add assertions so that the closer text that makes it stop is
  protected.
- Where: tests/cli.rs `crew_closer`.
- Done when: each mutant fails a test: (a) remove "On a conflict, run
  `git rebase --abort` so the branch is as before, and stop." from
  closer-branch.md; (b) remove "If a gate fails, stop."; (c) change the
  stop rule's list in closer.md to "(a git or Billet error)"; (d) all
  three together.

### D4 (P2) Tests for the permission rules (contract point 1)

- Change: protect "for this issue only" and the rule that an agent never
  starts `close` itself.
- Where: tests/cli.rs.
- Done when: each mutant fails a test: remove "for this issue only," from
  closer.md; remove `` `close` `` from the list in crew/SKILL.md "Your own
  choice".

### D5 (P3) Tests for where the person sees the closer

- Change: protect the flow table's step 5 and the lead's hand-over text.
- Where: tests/cli.rs (flow test near line 7547, a lead role test).
- Done when: each mutant fails a test: README row 5 back to "the person
  runs `blt close ID --reason ...`"; lead.md back to "The person closes the
  issue; never run `{{BLT}} close` yourself."

### D6 (P3) Clear refusal when the handoff does not record the code's place

- Change: when the last handoff has no `Worktree:`/`Branch:` lines,
  `blt-crew close ID` refuses with a message that says the handoff does not
  record where the code is, and a `Next:` line the person can follow.
  Today it prints `(branch )` and `Next: check out  in ...`.
- Where: crew/bin/crew `role_close`; tests/cli.rs.
- Done when: a test asserts the full refusal for such a handoff, and no
  refusal of `close` contains an empty branch name.

### D7 (P3) Tests for the safety checks in the steps

- Change: protect the checks that keep commits clean.
- Where: tests/cli.rs `crew_closer`.
- Done when: each mutant fails a test: remove "Before the commit,
  `git diff --cached --name-only` must show only those files ..." from
  closer-branch.md, and from closer-main.md; remove "If `git status
  --porcelain` still shows changes after the commit, stop." from
  closer-branch.md (and its main-mode match "if it shows others, stop.").

## Rejected points

| Point | Reason |
| --- | --- |
| Survived mutants M19, M20, M21, M22 (text "do not run the gates again" in main mode, "do not run the next steps", "Do not change code ... stop", "Do this from MAIN") | Not a contract point of their own; the tested "stop at once" covers M20 and M21. No test is required. |
| Gates run after every rebase that moves HEAD, not only when the code changed | Stricter than contract point 3 and safe; keep it. |

## Decided by the person

- lead-1: crew refuses before any step when the registry's directory is
  not in the main checkout's repository (also when it is not in git); the
  message gives the registry path, says whether it comes from BLT_DIR, and
  says that the issue must be closed by hand. A registry in a subdirectory
  of that repository must work with BLT_DIR and without it; fix and test
  (D1, contract point 6).
- Resume after a stopped closer: fix in B34. The person extended the
  contract (point 7, and point 2 refers to it); the lead wrote it into the
  description of B34 with `blt update` on the person's instruction (D2).

## Sources

- .blt/docs/6433a1/review/round-01/audit-lead.md (lead-1 … lead-6, the
  mutants and probes)
- `blt show B34` (contract points 1–7)
