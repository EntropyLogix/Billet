# Archive: B172

## Work

Added `blt-loop navigate cruise ID... [--profile NAME]` to run issues in order with a stop for the navigator after each lead decision:

- Reads `status`; stops for designer, architect, or contract audit; runs `dev`, checks the worktree fingerprint matches the handoff, and runs the lead audit.
- Stops on `changes needed` with the verdict, change counts by priority, `decision.md` path, and `Next:`.
- On `accepted`, runs the closer until the issue is closed and `close ID --finish` is no longer pending, then moves to the next ID. Closed issues with nothing left to do are skipped on a rerun.
- Supports an agent fallback list per profile role: advances to the next agent only when the role is not done and the agent printed a usage limit message, not quoted limit words or agent prose starting with limit words.
- Prints one line per step (role, agent, round, result), stores agent logs in the loop state folder, and resumes from `status` on rerun.
- Added `NextStep::Finish` and `close_finish_pending` in `src/loop/status.rs`, updated `src/loop/session.rs` so closer retries can run while `--finish` is pending, and updated `loop/README.md` (`## Navigator`) and the navigator role text.

## Decisions

- Round 01: navigator agreed with the lead's advice (no contract change) to fix D1–D5 (skip closed issues, match only real agent usage limit messages, add tests for limit-with-done and unfinished closer, use full command in README example).
- Round 02: navigator agreed with the lead's advice (no contract change) to fix D1–D3 (closer is done only after `close ID --finish`, ignore prose starting with limit words, test non-error JSON event with limit words).

## Rejected points

None.

## Commits

f43bae9dbac92c37690bb20a59713e3a0648c843 Add blt-loop navigate cruise
aeb6e25e1c8c0daa2f3e220fe23c18e162ada02d Close Add blt-loop navigate cruise: run issues with a stop for the navigator after each lead decision

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/77818e73ea/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/77818e73ea/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/77818e73ea/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/77818e73ea/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/77818e73ea/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/77818e73ea/review/round-02/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/77818e73ea/review/round-03/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/77818e73ea/review/round-03/conflict-fix.diff'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/77818e73ea/review/round-03/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/77818e73ea/review/round-03/handoff.md'
