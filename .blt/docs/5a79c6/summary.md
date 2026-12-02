# Archive: B24

## Work

- `blt` (CLI and MCP) and `blt-crew` use `BLT_DIR` when set and non-empty to read and write the named `.blt` directory directly, before linked-worktree redirection and upward search, and refuse invalid values without fallback.
- `show`, `check`, and `start` report the named registry when set from `BLT_DIR`, `check --json` always returns `{"registry": ..., "problems": [...]}`, and `blt init` ignores `BLT_DIR` and warns on both success and failure.
- The unlocated-worktree refusal now points to `BLT_DIR`, and `SPEC.md`, `README.md`, `crew/README.md`, and tests cover the behavior.

## Decisions

- `check --json` always returns `{"registry": ..., "problems": [...]}` even when `BLT_DIR` is unset, because no scripts use the old array shape and backward compatibility is not needed.
- `blt-crew` follows `BLT_DIR` inside B24, so crew uses the same registry as `blt` instead of claiming in one registry and writing crew documents in another.

## Rejected points

- Changing Windows `BLT_DIR` path resolution (`resolve_os` falls back to lexical `normalize` on non-Unix): rejected because there was no reproduction or defect evidence, and Windows resolves `..` lexically.

## Commits

1137a13 Let BLT_DIR name the registry explicitly
2ae380b Normalize expected Windows paths in BLT_DIR tests

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5a79c6/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5a79c6/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5a79c6/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5a79c6/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5a79c6/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5a79c6/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5a79c6/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5a79c6/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/5a79c6/review/round-03/handoff.md'
