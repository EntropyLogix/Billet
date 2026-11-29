# Handoff: B16, round 01

## Summary

Added Google Antigravity (`agy`) support to the Billet and blt-crew
documentation and installer. Antigravity receives the existing Billet
workflow through `AGENTS.md`, so no new Billet hook is required. blt-crew is
now installed in both Antigravity skill locations used by the CLI and
Antigravity 2.0.

## Changes

- Documented Antigravity discovery, its native SessionStart hook format, the
  lack of Claude Code hook imports, and `agy mcp add blt blt mcp` in the
  README agent-integration section.
- Added Antigravity invocation text to `crew/SKILL.md` and `crew/README.md`.
- Extended `crew/install.sh` with `--agy`, default installation into
  `~/.gemini/antigravity-cli/skills/blt-crew` and
  `~/.gemini/config/skills/blt-crew`, generated path permissions, link
  fallback, and matching uninstall behavior.
- Extended the crew installer and syntax tests for both Antigravity copies.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Antigravity integration facts are recorded | `README.md:416-427` records `AGENTS.md`, `.agents/hooks.json`, the non-import of `.claude/settings.json` and `.codex/hooks.json`, the `injectSteps` payload difference, and the MCP command. |
| Billet workflow reaches `agy` without a new hook | `agy --output-format text -p 'Read AGENTS.md in this workspace and output exactly the instruction line that tells you to run blt start.'` returned the fixed Billet instruction line. |
| Antigravity skill discovery works | After installing into a temporary HOME, `agy --output-format text -p '/skills'` listed `blt-crew` with its review-loop description. |
| Antigravity status invocation works | After the same installation, `agy --output-format text -p '/blt-crew status B16'` returned `Issue: \`B16\` (\`claimed\`, \`dev\`)` and `Next: \`blt-crew dev B16\``. |
| MCP registration works | `agy mcp add blt blt mcp` returned `Added MCP server "blt" (stdio)` and wrote `~/.gemini/config/mcp_config.json` with `command: "blt"` and `args: ["mcp"]`. |
| Installer copies, generated paths, and uninstall are covered | `tests/cli.rs:6205-6259` checks both Antigravity skill trees, valid generated files, and the usage command. `tests/cli.rs:6283-6297` checks removal of both copies and the command link. |
| The shown command syntax and frontmatter are covered | `tests/cli.rs:5962-6030` checks the usage forms, YAML frontmatter, Antigravity invocation text, and commands shown in the README files. |

## Checks run

- `sh -n crew/install.sh && sh -n crew/bin/crew && cargo fmt --check` passed.
- `git diff --check` passed.
- `cargo test --locked` passed with 11 unit tests, 42 CLI tests, and 0 doc tests.

## Disputed

None.

## Unrelated problems recorded

None.

Fingerprint: HEAD 28291b3ad3099657a901ebe9a26f1b8e0b58cce0 diff 4a25ac9479b0 untracked e69de29bb2d1
