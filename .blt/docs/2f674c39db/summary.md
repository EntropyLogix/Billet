# Archive: B241

## Work

Called `a.shutdown(std::net::Shutdown::Write).unwrap()` before `drop(b)` in `broken_pipe_stdout_exits_zero` (`tests/cli.rs`), so stdout hits `EPIPE` even if a sibling fork inherits `b` on macOS. No production code changed.

## Decisions

- Preparation (navigator, under decision 366): no designer, architect, or contract audit; lead auditor only, because the contract is small and clear.

## Rejected points

None.

## Commits

8bdf66e Shut down stdout write end in broken_pipe_stdout_exits_zero

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/2f674c39db/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/2f674c39db/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/2f674c39db/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/2f674c39db/sessions.jsonl'
