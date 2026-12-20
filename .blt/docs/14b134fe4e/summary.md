# Archive: B194

## Work

`blt-loop navigate` now accepts a missing `topics/` folder in `general` or in a chapter as no topics (for example after `git clone`, which drops empty folders). Commands that write a topic create the folder. An existing `topics` that is not a plain folder (such as a plain file or symlink) and other missing files (such as declared topic files) are still refused as before. Round 02 added tests for missing declared topic files when `topics/` is missing and for symlink `topics` paths in `general` and in a chapter.

## Decisions

None.

## Rejected points

None.

## Commits

d9f62a2aecafeb77cc4969c514fabed5dc03b8a5 Open navigator notes that lost empty topics folders

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/14b134fe4e/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/14b134fe4e/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/14b134fe4e/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/14b134fe4e/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/14b134fe4e/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/14b134fe4e/review/round-02/handoff.md'
