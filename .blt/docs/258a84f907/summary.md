# Archive: B177

## Work

Reports and decisions with no `## Verdict` heading now show `missing Verdict section` instead of `in progress` (`src/loop/issue.rs`). Untouched templates still show `in progress`. `blt-loop status` shows the state and `Next:` names the role that must repair the file (`src/loop/status.rs`). `close` and `accept` refuse a decision without `## Verdict` and name its path and missing heading (`src/loop/close.rs`, `src/loop/accept.rs`). `loop/roles/audit.md` and `loop/roles/lead.md` end with a check step that runs `blt-loop status ID`. `loop/README.md`, `tests/cli.rs`, `tests/loop_prompts/prompts.rs`, and the two audit snapshots are updated.

## Decisions

- `lead-1` (P3): accept as is, no change. Reason: unreadable file (mode 000) is rare and not in the contract (person's note, 2026-12-16 13:39 UTC).

## Rejected points

- `lead-1` (P3): an unreadable decision or report (mode 000) shows `missing Verdict section` and says the heading is missing. Reason: rare case not in the contract; the person accepted the current result.

## Commits

dd9f374 Show a report or decision with no Verdict section as broken

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/258a84f907/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/258a84f907/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/258a84f907/review/round-01/handoff.md'
