# Archive: B196

## Work

Added `pi` as a `blt-loop` agent in the same way as `opencode`, with session start, skill install/removal/fallback, token counts, and README updates. Detected Pi JSON assistant errors (`stopReason: "error"`) even after `agent_end` lines larger than 64 KB so usage limits switch agents and other errors retry once then fail. Updated `blt-loop report` to resolve Pi's `sessionDir` from `PI_CODING_AGENT_SESSION_DIR`, `<root>/.pi/settings.json`, `<agent dir>/settings.json`, or the default path (handling empty/`null` project overrides and UTF-8 BOMs), handle `~` and relative `PI_CODING_AGENT_DIR` paths, and use a recorded Pi supervisor session file only when its header ID matches.

## Decisions

- Accepted in round 08 with no audit: "Code as audited in round 07; its P1 is a rare report-only edge case after 3 rounds, moved to a follow-up issue for release 1.5.3" (follow-up: B202).
- Shipped in release 1.5.3 (no probe needed; Adam tried pi 1.10.0 by hand).

## Rejected points

None.

## Commits

9ec4ff1e231f4db92a1906d8f25eabfb4674a6ae Add pi as a blt-loop agent

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-02/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-03/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-03/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-03/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-03/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-04/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-04/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-04/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-04/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-05/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-05/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-05/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-05/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-06/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-06/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-06/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-06/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-07/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-07/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-07/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-08/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/9c9ae30b98/review/round-08/handoff.md'
