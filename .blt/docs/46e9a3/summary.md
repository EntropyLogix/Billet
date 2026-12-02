# Archive: B37

## Work

- Rewrote `crew/SKILL.md` and `crew/roles/*.md` (except `closer*.md` and `config.md`) in short, simple Basic English while keeping their rules and crew-read lines.
- Changed `crew/roles/auditing.md` so each auditor picks which high-risk changed-test points get mutants, runs only each point's tests, and lists tested and skipped points.
- Added the quiet tool-output and diff-first reading rule to `crew/roles/common.md`, and updated `crew/README.md` for both rule changes.

## Decisions

- Excluded `crew/roles/config.md` from rewriting, like `closer*.md`, because it landed on `main` after B37's contract was written and already used the same simple style.

## Rejected points

- Surviving mutants on prose and README rules (`M2`, `M5`–`M9` in round 02): rejected adding text-comparison tests because contract item 3 does not require mutants or tests for text points checked directly by diff or script.

## Commits

e94f5e4 Make the blt-crew skill and role texts short and simple
cf66dc9 Close the short and simple crew texts issue
8864175 Name the configurator text in the short crew texts issue

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/46e9a3/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/46e9a3/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/46e9a3/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/46e9a3/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/46e9a3/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/46e9a3/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/46e9a3/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/46e9a3/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/46e9a3/review/round-03/handoff.md'
