# Archive: B139

## Work

Stopped `blt-loop receive` before audit, push, or merge when a pull request adds a new issue whose number is already used in the local registry.

- Added `local_number_owner` in `src/loop/receive/contract.rs` to check issue number headers across `.blt/open` and `.blt/closed` in the main checkout, including local changes.
- Checked the target number for each new issue key in `src/loop/receive/candidate.rs` before renumbering or taking the pull request, stopping with `Verdict: not merged` and a `Next:` line on collision.
- Added test `loop_receive_stops_for_a_local_issue_with_the_same_number` covering untracked open, intent-to-add open, and staged closed local issues added before `receive` starts.

## Decisions

None.

## Rejected points

None.

## Commits

cb21ae31777bd72fba53d7643d23967d16d0a418 Stop receive when a new issue number is already used

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1e86dcf5ce/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1e86dcf5ce/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1e86dcf5ce/review/round-01/handoff.md'
