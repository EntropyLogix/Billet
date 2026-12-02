# Archive: B20

## Work

- `blt add --parent` creates `open` subtasks under an `open`, `claimed`, or `review` parent; `blt approve` approves `proposed` descendants in tree order; `blt revise` returns `open` descendants to `proposed` or refuses if any is `claimed` or `review`.
- `SPEC.md`, `README.md`, and `blt start` describe approval inheritance and state that subtasks only divide scope while new scope is a separate proposal.
- `crew` adds a shared splitting guideline (`crew/roles/splitting.md`) for designer, architect, developer, and lead, with tests for the rules and tree order.

## Decisions

Wait for the second auditor report before deciding round 01, because the lead audit ran in the same session that implemented B20.

## Rejected points

None.

## Commits

8795e05 Let subtasks inherit their parent's approval

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/59da94/review/round-01/audit-2.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/59da94/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/59da94/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/59da94/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/59da94/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/59da94/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/59da94/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/59da94/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/59da94/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/59da94/review/round-03/handoff.md'
