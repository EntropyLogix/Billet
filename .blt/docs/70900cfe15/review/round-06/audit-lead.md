# Audit: B157, round 06 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `b19c6a7374664ee89cd2dd25374d0a289cf2ea87`,
diff `2d85fa4c24cc`, untracked `5358bd08218f`. The probes ran in fresh
directories under `tmp/`; `git status --short` showed no worktree changes
from the probes.

## Findings

### lead-1 (P1) The name check misses valid YAML

- Kind: normal use
- Where: `src/loop/skill.rs:538-565`, `src/loop/skill.rs:581-585`.
- Problem: The check reads a few text forms, not the name in the YAML
  that Codex reads. A skill already loaded by Codex can share its name
  with a new alias. The refusal with no writes in Done when is not met.
- Reproduce: Use the round 05 D1 setup in a fresh home. In
  `~/.agents/skills/task-folder/SKILL.md`, put `"name": quick-check` and
  `description: A local check.` between `---` lines. Codex CLI 0.177.4
  `skills/list` lists one enabled `quick-check`. Run
  `loop/install.sh --codex --alias=quick-check`. It exits 0 without `Next:`,
  writes files, and Codex then lists two enabled skills named `quick-check`.
- Expected: Refuse the alias with exit 1 and `Next:`, leave both trees
  unchanged, and keep only the skill Codex already loads.

## Verified claims

- Round 05 D1: For `name: quick-check` and the nested `name: "nested-check"`,
  the installer exited 1 with `Next:` and left home and project trees
  unchanged. Local Codex `skills/list` still showed one skill in each case.
  `loop_install_alias_refuses_skill_name_from_skill_file` checks these
  refusals and both trees at `tests/cli.rs:26213-26241`. The wider YAML
  case fails; see `lead-1`.
- An alias the installer owns still updates. A probe ran the same alias
  install twice, with a changed `allowed-tools` line before the second
  run. It exited 0 and restored the line. The name scan skips owned
  aliases at `src/loop/skill.rs:581-585`.
- The shell release check (`install.sh:222-227`), PowerShell release
  check (`install.ps1:83-106`), and skill install (`loop/install.sh:287-304`)
  reach the same Rust check. Install and uninstall with an alias call
  `validate_alias` at `src/loop/skill.rs:1570-1573` and `1778-1782`.
- A probe checked the alias text, the relative path, the argument
  placeholder and equal `allowed-tools` in all four roots. Refresh
  without the option, rename and removal worked. In a fresh home, the
  install without an alias matched the base in file bytes, modes and
  command link. The test at `tests/cli.rs:25883-26065` also checks the
  text, tools, update and removal. `README.md:157-167` and
  `loop/README.md:713-725` name the option and removal.
- A probe refused `Bad`, `loop` and `blt-loop` with `Next:` and no tree
  changes. The tests for bad names and for the PowerShell preflight
  also passed. The handoff has no contract note IDs.
- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets
  --quiet -- -D warnings`, `sh -n install.sh`, `sh -n loop/install.sh`
  and `git diff --check` passed. Both `cargo test --locked --quiet`
  and `cargo +1.89 test --locked --quiet` passed: 588 passed, 1 ignored
  in each run.
- No mutants: probes checked the changed name check and alias behavior.
  Text and README points need none.

## Not verified

- No native Windows PowerShell 5.1, Git Bash or macOS run. The Linux
  PowerShell test does not cover native Windows link permissions.
- No live model call of the alias. The probes check the alias text and
  the local Codex skill list, not a model response.
