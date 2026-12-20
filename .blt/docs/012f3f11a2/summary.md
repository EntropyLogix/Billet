# Archive: B171

## Work

Added OpenCode (`opencode`) as an agent in blt-loop:

- Accepted `opencode` in loop file profiles and `supervisor.default`, passing model and effort as `--model MODEL#EFFORT`.
- Started and waited on `opencode run --auto --format json` role sessions in `session start` and `session one` with prompt `@blt-loop ROLE ID`, reading `sessionID` from the JSON log and resuming `session answer` with `--session ID`.
- Added `opencode` to `session probe` and refused `session answer` when `sessionID` is missing from the log.
- Read OpenCode `step_finish` token counts in `report` (input, output plus reasoning, cache read, cache write), skipping non-JSON lines that start with `{`.
- Added `--opencode` to the installer, checking own path (`${XDG_CONFIG_HOME:-~/.config}/opencode/skills/blt-loop`), `~/.claude/skills/blt-loop`, then `~/.agents/skills/blt-loop`, with own path as fallback.
- Updated `loop/README.md`, `loop/SKILL.md`, `loop/roles/config.md`, `README.md`, and affected snapshots using neutral example names.

## Decisions

- Round 01: navigator agreed with the lead's advice (no contract change) to fix `lead-1` (missing `sessionID` resume test), `lead-2` (skill lookup order and fallback test), and `lead-3` (skip non-JSON `{` lines before valid `step_finish` lines in `report`).

## Rejected points

None.

## Commits

90974b82d7a10896267a51855b6ca8dd25db3280 Support opencode in blt-loop
b0b412367b75e4f607588b15856afbeb1dad36b7 Close Support opencode in blt-loop

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/012f3f11a2/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/012f3f11a2/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/012f3f11a2/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/012f3f11a2/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/012f3f11a2/review/round-02/conflict-fix.diff'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/012f3f11a2/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/012f3f11a2/review/round-02/handoff.md'
