# Archive: B33

## Work

`blt init` and the MCP `init` tool now print the absolute path of an existing parent registry when they refuse to nest `.blt` in a subdirectory (`refusing to nest .blt under existing registry at <abs>/.blt`). Before, `diagnostic_path` cut the path to `.blt`.

## Decisions

The person skipped the audit (no reason recorded).

## Rejected points

Relative registry path in the init nesting refusal: an MCP client does not know the MCP server's current directory, so a relative path would not help there.

## Commits

c69b264 Name the registry path in the init nesting refusal

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/91ed2a/review/round-01/handoff.md'
