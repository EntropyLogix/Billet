# Archive: B42

## Work

Added the archivist role (`blt-crew archive ID...`, `--release NAME`), `crew/roles/archivist.md`, and `crew/templates/summary.md`. Crew checks closed issues and saved documents, validates `summary.md` with `--finish` (warns over 3072 bytes), removes old documents, and commits only `.blt/docs/KEY/`. Updated `status`, `SKILL.md`, `README.md`, `flow`, and tests.

## Decisions

- Make archivist a two-step agent role, not script text rules, because rules gave long copies and empty commit lists on real issues.
- Rebase only B42 onto `main` and drop old copies of merged issues that blocked rebasing.

## Rejected points

- Script text extraction: replaced by the agent role.
- Changing `status ID` (`Next: none`) or `status ID ROUND` for archived issues: out of contract.

## Commits

53f8462 Add an archivist role that sums up closed issues and removes their documents

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-03/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-04/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-04/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-04/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-05/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-05/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-05/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-06/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-06/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-06/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-07/audit-2.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-07/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-07/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-07/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-08/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-08/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-08/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-09/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-09/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3bb20d/review/round-09/handoff.md'
