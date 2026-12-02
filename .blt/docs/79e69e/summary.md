# Archive: B18

## Work

- Added per-command CLI help (`blt help CMD`, `blt CMD --help`, `blt CMD -h`) with an 80-column synopsis, option lines, examples, and `approve`/`revise` subtask lines, while keeping `--help` and `-h` as plain text after `--`, in option values, and in MCP.
- Added the wrapped synopsis and `See 'blt help CMD'.` to CLI usage errors (exit 2), made `blt help UNKNOWN` and `blt help CMD EXTRA` exit 2, and updated general help with self-describing placeholders and a `blt help CMD` pointer.
- Updated `SPEC.md`, `README.md`, `TESTING.md`, and CLI contract tests to enforce a page for every command.

## Decisions

- `blt help approve` and `blt help revise` must each explain in one sentence how the command treats subtasks (matching `SPEC.md` after B20), with a test check. Reason: B20 made `approve` and `revise` cascade to subtasks, so the CLI help had to state that behaviour.

## Rejected points

- Byte-for-byte check of general help. Reason: property tests for placeholders, layout, 80-column lines, and the `blt help CMD` pointer cover the contract without brittle snapshot matching.
- Special-casing `blt help --json`. Reason: reporting `unknown command --json` matches `blt help UNKNOWN`, and the contract asks for nothing else.
- Making `blt dep UNKNOWN ID1 ID2` exit 2 instead of 1 (`issue ID1 not found`). Reason: `dep` subcommand parsing was outside B18.

## Commits

1b271b3 Add per-command CLI help

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-03/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-04/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-04/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-04/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-05/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-05/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/79e69e/review/round-05/handoff.md'
