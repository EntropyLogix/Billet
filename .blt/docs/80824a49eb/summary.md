# Archive: B109

## Work

Closed as not done after five review rounds. The work tried to make `blt-loop contribute`, `sync` and `receive` refuse non-GitHub hosts cleanly with manual `Next:` advice while keeping GitHub Enterprise and Git-only `sync` working. Each round found new host-parsing edge cases (preflight order, `gh` absent, SCP URLs, fork host checks, port 443 SSH, SSH aliases, and SSH URL user matching), so no code was merged.

## Decisions

- Closed not done (Adam, 2026-12-20): a half GitHub-only guard for other hosts is a stopgap with no user; five rounds showed it grows into SSH alias and fork host parsing. Full GitLab support waits until a GitLab user asks.

## Rejected points

- Failed push URL read and bracketed IP advice in `receive`: kept as prior proposals, outside the round 04 D1 repair.

## Commits

None merged. Closing commit: 4a4a4d3 Close the GitLab message and cruise state issues in the registry

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-02/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-02/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-02/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-03/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-03/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-03/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-04/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-04/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-04/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-05/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-05/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/review/round-05/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/80824a49eb/sessions.jsonl'
