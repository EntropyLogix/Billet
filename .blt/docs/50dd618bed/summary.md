# Archive: B121

## Work

- `src/loop/close/git.rs`: in closer forward moves (B112) and `close --finish` conflict fixes (B116), support submodules by rerunning gates on merged code and checking that each merged gitlink matches the audited diff or main; refuse when proof fails.
- `src/loop/receive/take.rs` and `src/loop/receive/preflight.rs`: in `receive` (B134), use `skip-worktree` to take pull requests overlapping a nested checkout in main without changing it; refuse overlapping paths or issue keys that are not inside the nested root.
- `blt-loop accept` (B158 round 06 note): list an untracked nested Git repository once without `git add`.
- `tests/cli.rs`: tests with real submodules and nested checkouts, plus round 02 tests for the four guards: base-gitlink condition, `set_nested_skip`, overlap refusal, and issue-key guard.

## Decisions

- Round 01: Adam, through the navigator, chose to add tests for lead-1 to lead-4 and keep every guard, with no contract change.

## Rejected points

None.

## Commits

42a6ed89167574115682a53c26a3e200943c2728 Support submodules and nested checkouts in blt-loop

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/50dd618bed/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/50dd618bed/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/50dd618bed/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/50dd618bed/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/50dd618bed/review/round-02/conflict-fix.diff'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/50dd618bed/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/50dd618bed/review/round-02/handoff.md'
