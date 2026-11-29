# Audit: B16, round 01 (lead auditor)

## Verdict

changes needed

## Code state

WARNING: CHANGED since the handoff. `blt-crew` reports the same current
fingerprint values as the handoff (`HEAD 28291b3ad3099657a901ebe9a26f1b8e0b58cce9`,
`diff 4a25ac9479b0`, `untracked e69de29bb2d1`) but marks the code state as
changed. I audited the current tree as instructed.

## Findings

### lead-1 (P2) README Antigravity integration facts are not protected by tests

- Where: `README.md:416-427`, `tests/cli.rs:5962-6030`
- Problem: The contract requires the README agent-integration section to record how `agy` reads `AGENTS.md`, handles SessionStart hooks, and registers `blt mcp`. It also requires the README to name `agy`. The current test checks the usage forms and one string in `crew/SKILL.md`, but it does not assert any of those README facts or the README name.
- Reproduce: In a temporary copy, remove the Google Antigravity integration section and its Antigravity name from `README.md`. `cargo test --locked --test cli crew_shows_people_only_the_usage_forms` still passes.
- Expected: Add a test that fails when the README loses the required `agy` integration facts and name, including the `AGENTS.md` workflow, hook behavior, MCP command, and shown Antigravity command.

### lead-2 (P2) The no-hook `blt init` decision for `agy` is not protected by tests

- Where: `README.md:422-424`, `tests/cli.rs` agent-integration tests
- Problem: The contract requires the implementation decision to depend on whether `agy` receives the `blt start` workflow from `AGENTS.md`. The suite exercises Claude Code and Codex initialization, but it has no assertion for Antigravity's no-hook path or for the documented reason that no Antigravity hook is installed.
- Reproduce: In a temporary copy, change the README statement that `blt init` does not add an Antigravity hook to say that it adds one. `cargo test --locked --test cli init_installs_agent_integrations_idempotently` still passes.
- Expected: Add coverage for the Antigravity initialization decision, either by an integration test that verifies the AGENTS.md-driven workflow and absence of an Antigravity hook, or by an equivalent executable `agy` probe and a testable recorded result.

## Verified claims

- `cargo test --locked` passed with 11 unit tests, 42 CLI tests, and 0 doc tests.
- `sh -n crew/install.sh`, `sh -n crew/bin/crew`, `cargo fmt --check`, and `git diff --check` passed.
- `agy --output-format text --print-timeout 45s -p 'Read AGENTS.md in this workspace and output exactly the instruction line that tells you to run blt start.'` returned the fixed Billet instruction line from `AGENTS.md`.
- `agy --output-format text --print-timeout 30s -p '/skills'` listed `blt-crew` with its review-loop description.
- `agy --output-format text --print-timeout 90s -p '/blt-crew status B16'` returned the B16 status and `Next: blt-crew audit B16`.
- In a temporary HOME, `agy mcp add blt blt mcp` returned `Added MCP server "blt" (stdio)` and wrote `.gemini/config/mcp_config.json` with `command: "blt"` and `args: ["mcp"]`.
- In a temporary HOME, `crew/install.sh --agy --bin=DIR` created both Antigravity skill trees and the command link. `--uninstall --agy --bin=DIR` removed both trees and the link.
- A mutant omitting the Antigravity 2.0 installation was killed by `crew_install_and_uninstall` at `tests/cli.rs:6227`.
- A mutant omitting Antigravity CLI uninstallation was killed by `crew_install_and_uninstall` at `tests/cli.rs:6289`.
- A mutant removing the explicit Antigravity invocation from `crew/SKILL.md` was killed by `crew_shows_people_only_the_usage_forms` at `tests/cli.rs:6010`.
- A mutant making the SKILL.md description an invalid unquoted YAML scalar was killed by `crew_shows_people_only_the_usage_forms` at `tests/cli.rs:5993`.
- A temporary-copy `agy -p '/blt-crew dev B16'` run reached the review-state refusal and printed the crew `Next:` command, confirming the Antigravity skill invocation path is active.

## Not verified

- The external Antigravity 2.0 client and its legacy `~/.gemini/antigravity/skills/` discovery path were not independently run in this environment. The CLI path and the documented config path were verified through `agy` and the installer probes above.
