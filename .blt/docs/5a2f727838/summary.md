# Archive: B179

## Work

Added `blt-loop navigate commit`, the optional `navigator_commit` loop file setting (default `off`), automatic notes commits after each edit when `on`, and a `blt-loop config` warning when notes live inside the project repository.

- `navigate commit` commits only changed notes files (`git commit --only -- PATHS`), leaves other staged or changed files untouched, names the edits since the last commit (or uses a short count for many edits), and exits 0 with no commit when there are no changes.
- When `navigator_commit` is `on`, each notes edit commits after writing its files and does not print `Not committed`.
- During a merge, rebase, or cherry-pick, the commit is skipped and `Not committed: REASON` is printed.
- On a failed `git add` or `git commit`, the index entries of the changed notes paths are restored (leaving pre-staged notes and unborn branches intact) and Git's failure reason is printed after `Not committed:`.
- `blt-loop navigate` shows the setting, and `loop/roles/navigator.md`, `loop/roles/config.md`, and `loop/README.md` cover it in Basic English.

## Decisions

- Round 01 rework (lead-1): the navigator, acting for the person, agreed to restore the Git index on failed notes commits and print Git's reason after `Not committed:`. No contract point changed.
- Round 02 conflict resolution: the person approved the rebased merge diff after the gates passed.

## Rejected points

None.

## Commits

95a7f1ef8ad5c7a7d24a54578b6cb326acd9ee36 Commit navigator notes with blt-loop navigate commit

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/5a2f727838/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/5a2f727838/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/5a2f727838/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/5a2f727838/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/5a2f727838/review/round-02/conflict-fix.diff'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/5a2f727838/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/5a2f727838/review/round-02/handoff.md'
