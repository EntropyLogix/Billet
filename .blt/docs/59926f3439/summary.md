# Archive: B182

## Work

Kept round stats in `.blt/stats.jsonl` so they survive `blt-loop archive`, added `blt-loop stats [--by agent|role|issue] [--json]`, and added the `"stats"` loop file setting (default on).

- Each record stores issue, round, role, agent and model (or `by hand`), start and end time, verdict, findings, and changes by priority.
- Rewriting `.blt/stats.jsonl` keeps lines it cannot parse as records and keeps unknown fields of known records.
- `archive` collects and commits `.blt/stats.jsonl` including rounds started by hand.
- `blt-loop stats` only reads: it writes no file and counts rounds not yet in `.blt/stats.jsonl` from their round documents.
- When `"stats"` is off, nothing is written and `blt-loop stats` says collection is off.
- `loop/roles/navigator.md`, `loop/roles/config.md`, `loop/README.md`, and `README.md` cover `blt-loop stats`, quality notes, and the read-only behavior in Basic English.

## Decisions

- Round 01 (lead-1, lead-2): rework to test archive-time collection of by-hand rounds and to preserve unreadable lines and unknown fields when rewriting `.blt/stats.jsonl`.
- Round 01 (lead-3): the person changed contract point 3 and `Done when` so `blt-loop stats` only reads and writes no file, counting unarchived rounds from their round documents.
- Round 02 conflict resolution: the person approved the rebased merge diff after the gates passed.

## Rejected points

None.

## Commits

9d47b3bb3e424797d54afedcecfef4b664885fb1 Keep round stats after archive and show them by agent

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/59926f3439/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/59926f3439/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/59926f3439/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/59926f3439/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/59926f3439/review/round-02/conflict-fix.diff'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/59926f3439/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/59926f3439/review/round-02/handoff.md'
