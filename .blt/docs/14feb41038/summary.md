# Archive: B264

## Work

A navigator scope is bound to the identity of its locked directory (works on Linux, macOS, Windows). `Scope::current_dir` is false for a missing or replaced directory. `Scope::open` retries when the directory goes away during lock. After notes recovery, the old state is dropped and `loop.json` is read again before a write.

## Decisions

- Continue round 02 in the issue worktree by full path: the tool refused to add it to the session.
- Merge only after release 1.5.6, and after native macOS and Windows runs.

## Rejected points

- Guard with no test that does no harm (`Setup::Retry` in `load_nav`): P4, not a round.
- Windows delete-pending `PermissionDenied`: not verified, no Windows machine.

## Commits

efff622 Keep navigator locks valid when their directory is deleted or made again
(closing commit fa42408)

## Full documents

git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14feb41038/architecture.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14feb41038/questions/01-dev.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14feb41038/review/round-01/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14feb41038/review/round-01/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14feb41038/review/round-01/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14feb41038/review/round-02/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14feb41038/review/round-02/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14feb41038/review/round-02/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14feb41038/review/round-03/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14feb41038/review/round-03/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14feb41038/review/round-03/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14feb41038/sessions.jsonl'
