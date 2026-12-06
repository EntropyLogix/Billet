## Question

The architect of B95 needs two decisions before writing the contract.
Draft and evidence: `.blt/docs/4e562c/architecture.md`.

**Evidence.** A probe in temporary repositories (plain files in place of
`blt`): an issue made in the fork (`.blt/open/KEY.md`), a code commit, a
close commit (`.blt/open/KEY.md` moved to `.blt/closed/KEY.md`).

- `git cherry-pick` of the close commit onto `upstream/main` stops with a
  conflict (`DU .blt/closed/KEY.md`): upstream never had the open file.
  So the design's plan (pick the code, close and archive commits) stops
  for every issue made in the fork.
- After upstream took the work with a new number, `git rebase
  upstream/main` of the fork's `main` stops with a conflict
  (`AA .blt/closed/KEY.md`): the fork has the old number. So
  `Next: after the merge, blt-loop sync` stops every time.

**Decision 1: the issue files on the branch, and sync after the merge.**

- Option A (recommended). contribute cherry-picks only the code commits.
  Then it puts the issue's files (`.blt/closed/KEY.md` and
  `.blt/docs/KEY/`) on the branch as they are on `main` now, in one commit
  `Close <issue title>`, then the `Renumber <issue title>` commit. Output:
  `Picked:` lines only for code commits, then
  `Committed: HASH Close <issue title>` (the design's `Picked:` lines for
  the close and archive commits go). sync, before its rebase, drops the
  local commits that change only `.blt` files of issues that are closed
  upstream, and in a conflict that is only in such files it takes the
  upstream copy. Any other conflict stops as in the design.
- Option B. As the design: cherry-pick the close and archive commits.
  This works only when the issue was made upstream and the fork took it
  before work. sync stays a plain rebase, so after each merge the person
  fixes the conflict by hand.

**Decision 2: "already upstream".** The design says "the key is in the
upstream `.blt`". An issue that the owner made upstream (open) and a
contributor did in the fork has its key in upstream `.blt/open/`.

- Option A (recommended). "Already upstream" means the key is in upstream
  `.blt/closed/`. An issue open upstream goes on, and keeps its upstream
  number (no renumber).
- Option B. As the design: any upstream copy of the key ends contribute
  with `B96 is already upstream as B96.` and `Next: none`.

Answer with the option for each decision, or another rule.

## Answer

1A, 2A. Two cases to cover: (1) a local commit that changes .blt files of more than one issue (for example two issues added in one commit): sync
  removes from it only the files of issues closed upstream and keeps the rest. (2) With 2A, the branch removes .blt/open/KEY.md that upstream has,
  and keeps notes that the owner added upstream after the fork took the issue; if sync cannot do this without a conflict, it stops and does not
  overwrite.
