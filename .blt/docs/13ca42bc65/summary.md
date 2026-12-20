# Archive: B125

## Work

- `src/loop/text.rs`, `src/loop/receive.rs`, `src/loop/receive/take.rs`, `src/loop/receive/contract.rs`, `src/loop/sync.rs`, `src/loop/sync/contribute.rs`: print numbered step lists at start, `Step N/M: NAME` before each step (with duration when over a minute), and `Stopped at step N/M: NAME` before `Verdict:` and `Next:` on a stop.
- `src/loop/work.rs` and `src/loop/session.rs`: print `Planned roles:` at start and `Step:` before each role session starts.
- `loop/SKILL.md` and `loop/README.md`: tell the agent to give a one-line notice before `receive`, `contribute` or `work`, and to read the `Steps:` and `Step` lines.
- `tests/cli.rs` and `tests/snapshots/loop/**`: check step lists, step lines, CI wait limit from `ci_wait_seconds`, and stop lines.

## Decisions

- 2026-12-08: the person moved B125 out of 1.5.0 to 1.5.2 to do it in Rust after the port (B129, 1.5.1). Accepted in round 01 with no contract change.

## Rejected points

None.

## Commits

f34879b754e5567fb96d4673619165abc5c9bd3e Print step lists and step lines for long loop steps

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/13ca42bc65/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/13ca42bc65/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/13ca42bc65/review/round-01/handoff.md'
