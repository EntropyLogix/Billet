# Archive: B21

## Work

- `blt-crew` redirects from a linked worktree to the main checkout's registry, refuses a bare repository or a missing main registry, and ignores inherited internal environment variables (`ROOT`, `CODE`, `BRANCH`, `BLT`, `WORKTREE`).
- `blt-crew dev` records `Worktree:` and `Branch:` in the handoff; `status` and auditors show them and compute the fingerprint in that worktree.
- Role instructions render every `blt` call as `cd <Root> && blt ...`, and `crew/README.md` and `README.md` document the worktree workflow and `bN-short-slug` branch names.

## Decisions

- Redirect `blt-crew` from a linked worktree to the main checkout instead of refusing, so `blt-crew` works from the code worktree (round 01).
- Render every `blt` command in role instructions and headers as `cd <Root> && blt ...`, so agents run `blt` in the main registry directory (round 01).
- Rebase onto `main` before the round 02 handoff, so the audit checks resolving the conflict with B16 (round 01).
- Apply the new "no comments in code" rule (`f5bd3c1`) to B21's changes as well, to keep the code aligned with `AGENTS.md` (round 02).

## Rejected points

None.

## Commits

fbbf217 Fix linked worktree review loop
575263d Fix linked worktree review loop edge cases

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/40bb9f/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/40bb9f/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/40bb9f/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/40bb9f/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/40bb9f/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/40bb9f/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/40bb9f/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/40bb9f/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/40bb9f/review/round-03/handoff.md'
