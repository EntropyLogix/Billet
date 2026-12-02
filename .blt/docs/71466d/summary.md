# Archive: B39

## Work

- Added an optional contract auditor (`blt-crew audit ID` on a proposal) that writes or rewrites `contract-audit.md` from a new template with a verdict and numbered findings with priorities.
- Updated `blt-crew status ID` to show a proposal's contract-audit report and verdict, and to list the optional audit in `Next:` after the architect's note and before `blt approve`.
- Passed `contract-audit.md` to the designer and architect prompts so they answer its findings, and updated `SKILL.md`, `crew/README.md`, `blt-crew flow`, and CLI tests.

## Decisions

- Keep the unrelated test-gate failure from archive changes in `crew/README.md` outside B39 and handle it separately, so B39 stays within its contract.

## Rejected points

- Round 04 `lead-1` (full test gate failure in `crew_review_loop`): rejected as out of B39's scope because uncommitted archive text in `crew/README.md` broke the flow assertion, while B39's checks passed without that unrelated change.

## Commits

5e62594 Add optional contract audit
7d100ed Close optional contract audit issue

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/71466d/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/71466d/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/71466d/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/71466d/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/71466d/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/71466d/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/71466d/review/round-03/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/71466d/review/round-04/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/71466d/review/round-04/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/71466d/review/round-04/handoff.md'
