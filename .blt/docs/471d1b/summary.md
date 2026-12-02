# Archive: B16

## Work

- Kept `blt init` unchanged without an Antigravity hook because Google Antigravity (`agy`) reads `AGENTS.md` directly.
- Updated `crew/install.sh` with `--agy` to install and remove `blt-crew` in `~/.gemini/antigravity-cli/skills/blt-crew` and `~/.gemini/config/skills/blt-crew`.
- Documented and tested `agy` integration (`AGENTS.md`, `.agents/hooks.json`, `agy mcp add blt blt mcp`, `/blt-crew` invocation, and skill frontmatter `name`) in `README.md`, `crew/README.md`, `crew/SKILL.md`, and `tests/cli.rs`.

## Decisions

- Exempted B16 from the linked-worktree rule in `AGENTS.md` and kept the work in the main checkout (committing only B16 files), because the work started before `075ed7f` added that rule.

## Rejected points

- Untested README note on `~/.agents/skills` (mutant m1c): not required by the contract.
- Untested Antigravity fallback paths in `crew/SKILL.md` (mutant m3f): not required by the contract, and the installer always links `blt-crew` onto `PATH`.
- Untested `sed` substitution for the Antigravity CLI path (mutant m3h): equivalent because the path is always under `$HOME`.
- Untested extra `agy` mentions in `crew/README.md` (mutants m4c, m4d): the required `/blt-crew dev ID` line is already tested.

## Commits

6a8cbb3 Support Google Antigravity in Billet and blt-crew

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/471d1b/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/471d1b/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/471d1b/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/471d1b/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/471d1b/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/471d1b/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/471d1b/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/471d1b/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/471d1b/review/round-03/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/471d1b/review/round-04/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/471d1b/review/round-04/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/471d1b/review/round-04/handoff.md'
