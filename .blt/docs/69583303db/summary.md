# Archive: B212

## Work

Named the cause of the flaky test `loop_archive_finish_stops_at_late_issue_read`: the test wrote the executable `blt` shim with `fs::write` in the test process, so a fork from another test thread could inherit the write descriptor and cause Linux `ETXTBSY` on exec (which `src/loop/issue.rs` turns into exit 2 with no output).

In `tests/cli.rs`, added `write_script` to write executable shims and set mode 755 in a child `sh` process, and updated `archive_blt_shim` and `add_archive_git_shim` to use it. No product code changed. Other fixtures with the same race were recorded in B217.

## Decisions

None. Accepted in round 01 with no contract change.

## Rejected points

None.

## Commits

7658300 Fix flaky test loop_archive_finish_stops_at_late_issue_read

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/69583303db/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/69583303db/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/69583303db/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/69583303db/sessions.jsonl'
