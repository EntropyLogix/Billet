# Archive: B41

## Work

- `blt start` (plain, `--json`, `--hook-json`, and MCP `start`) appends `.blt/memory.md` after the workflow when facts exist, and keeps returning the workflow with a warning pointing to `blt check` if memory cannot be read.
- The workflow says project facts are below while keeping `blt remember TOPIC TEXT` and `blt recall [TOPIC]`, and `blt check` warns without error when `.blt/memory.md` is larger than 2048 bytes.
- Updated `SPEC.md`, `README.md`, and tests for automatic memory loading, error warnings, and the 2048-byte limit.

## Decisions

None.

## Rejected points

None.

## Commits

2ae09ae Give the project memory in blt start

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5ab99d/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5ab99d/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5ab99d/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5ab99d/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5ab99d/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5ab99d/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5ab99d/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5ab99d/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5ab99d/review/round-03/handoff.md'
