# Archive: B30

## Work

Removed all subtask support from `blt`, `blt-crew`, docs, and tests: no `--parent`, dotted keys or handles, `tree` command or MCP tool, `parent` field, `deferred_by`, or descendant and cascade rules. Old `parent` lines and dotted keys are invalid with no read tolerance or migration, and `blt check` reports them. Large work now stays in one issue with ordered steps in `## Steps` of the architecture document, while `blt dep add` is only for existing or out-of-scope blockers.

## Decisions

- Large work stays in one issue everywhere (`crew`, `## Steps` template, `blt start`, `SPEC.md`, `README.md`, and B30): the architect divides work only in the architecture document and never opens part issues, because the supervisor (B35) runs one loop per issue. `blt dep add` stays only for existing or out-of-scope blockers; new scope is a separate proposal.
- Keep `.blt` unchanged on the B30 branch; strip `parent` from all `.blt` files on `main` right after merge and before installing the new binary, because the old binary writes `parent` back until replaced.
- Clean other registries (EntropyFX, AnomalyProtocol, Forge) after B30 finishes, not inside B30.

## Rejected points

- M16 (`tree` kept in `JSON_CMDS`): equivalent mutant, because `blt --json tree B1` and `blt tree B1 --json` still fail with `unknown command tree` (exit 2).
- lead-1 (mutants R15-R17 adding a one-issue-per-step sentence outside compared passages): no finite test set closes that mutant class, full-text checks are brittle golden tests with no behavioral value, and B32 rewrites `blt start` anyway; refused-word lists guard the rest of the text.

## Commits

263573a Remove subtasks from blt and blt-crew
4c79b0a Update the issue registry

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/4d95e3/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/4d95e3/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/4d95e3/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/4d95e3/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/4d95e3/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/4d95e3/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/4d95e3/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/4d95e3/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/4d95e3/review/round-03/handoff.md'
