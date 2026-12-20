# Archive: B203

## Work

Changed `Contribution::files` in `src/loop/sync/contribute.rs` to run `git diff --name-status --no-renames` instead of `-M`.
Git now always lists a removed issue file as `D` and a new issue file as `A`, so `loop_sync_takes_the_owner_s_notes_on_an_issue_open_upstream` no longer depends on rename detection.
Updated `loop_contribute_marks_every_secret_pattern_without_rename_detection` in `tests/cli.rs` to expect `A config.pem (looks like a secret)` and `D config.txt`.

## Decisions

None.

## Rejected points

None.

## Commits

a4814456fd4f2080e032ab45a96f025bed8a2ddb List contribute files without rename detection

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/511600fa64/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/511600fa64/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/511600fa64/review/round-01/handoff.md'
