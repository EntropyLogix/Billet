# Archive: B245

## Work

Removed the external-constraint comment exception from `AGENTS.md` so the rule is `No comments in code. Names and tests say why.` Removed all four Rust comments in `src/loop/navigate/batch.rs` and `tests/cli.rs` (including the one added by `8bdf66e`), keeping the Git and macOS reasons in helper names. Changed no behavior. Accepted in round 01.

## Decisions

None.

## Rejected points

- Add `install.ps1` to this round: B245 covers `*.rs` comments only; the PowerShell comments were tracked separately in B246.

## Commits

8b56b19 Remove all comments from code
9724e47 Close Remove all comments from code

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/8494f766c1/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/8494f766c1/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/8494f766c1/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/8494f766c1/sessions.jsonl'
