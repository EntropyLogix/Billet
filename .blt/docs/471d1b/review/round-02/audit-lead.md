# Audit: B16, round 02 (lead)

## Verdict

changes needed

## Code state

The crew fingerprint reports `matches the handoff` for HEAD `8da731737ad7eef303ac0363d04019b4e67b7dcb`, diff `9e460ddf7818`, and untracked `e69de29bb2d1`. The round-02 code state was unchanged during this audit after removing the test issue accidentally created by an initial probe.

## Findings

### lead-1 (P2) Crew README Antigravity syntax is not protected by a test

- Where: `tests/cli.rs:6060-6080` and `crew/README.md:22-25`
- Problem: The contract requires `crew/README.md` to name `agy` and show its `/blt-crew` command. The existing `crew_shows_people_only_the_usage_forms` test validates only that commands which happen to be shown are valid usage forms. It does not require the Antigravity line to be present.
- Reproduce: In a temporary copy, remove the line “In Antigravity (`agy`), start a role with `/blt-crew dev ID`.” `cargo test --locked --test cli crew_shows_people_only_the_usage_forms` still passes. This is the surviving `d5` mutant from the audit.
- Expected: The targeted test fails when the required Antigravity command line is removed and passes with `crew/README.md` containing that line.

## Verified claims

- The round-01 D1 README contract is present at `README.md:416-427` and `README.md:436-454`. `readme_documents_antigravity_integration_contract` passed at `tests/cli.rs:1389-1406`. A temporary mutant changing the README's `Google Antigravity (`agy`)` identifier made that test fail.
- The round-01 D2 initialization contract is implemented by the existing two-client integration list in `src/integration.rs` and exercised at `tests/cli.rs:1409-1436`. A temporary mutant adding `.agents/hooks.json` to that list made `init_keeps_antigravity_on_agents_without_a_hook` fail.
- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` passed. The test suite reported 11 unit tests, 44 CLI tests, and 0 doc-tests failed.
- The Antigravity installer copies both skill trees and removes them. `crew_install_and_uninstall` passed at `tests/cli.rs:6237-6340`. A temporary mutant omitting the CLI skill installation made that test fail.
- `crew/SKILL.md:1-36` has valid frontmatter and names the Antigravity explicit invocation and both skill paths. `crew_shows_people_only_the_usage_forms` passed at `tests/cli.rs:5999-6080`; a temporary mutant removing the phrase “Antigravity `agy`” made it fail.
- The actual `agy` 1.5.20 CLI loaded the installed Antigravity skill in an isolated project. `agy -p '/blt-crew status B1'` returned the `blt-crew` status and `agy -p '/blt-crew dev B1'` claimed B1 and created the round-01 handoff before reporting that the probe issue had no contract.
- A live hook probe with `.agents/hooks.json` ran the Antigravity SessionStart command and created its marker, while equivalent `.claude/settings.json` and `.codex/hooks.json` markers remained absent. A temporary `agy mcp add blt blt mcp` probe wrote `.gemini/config/mcp_config.json` with `command: blt` and `args: ["mcp"]`.

## Not verified

None.
