# Audit: B157, round 05 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `b19c6a7374664ee89cd2dd25374d0a289cf2ea87`,
diff `c84f415a5ff2`, untracked `d8fc6ef7feb7`. The worktree was unchanged
after the probes.

## Findings

### lead-1 (P1) Check the name the agent loads, not just the directory name

- Kind: normal use
- Where: `src/loop/skill.rs:519-535`, `src/loop/skill.rs:650-655`.
- Problem: The check looks only at the path made from the alias name.
  Codex can load an installed skill by the name in its `SKILL.md` even
  when the directory has a different name. The installer accepts a taken
  name and writes a second skill. This is a name lookup issue in a root
  the installer already checks.
- Reproduce: In a fresh home, put a skill in
  `~/.agents/skills/task-folder/SKILL.md` with the YAML fields
  `name: quick-check` and `description: A local check.` Codex CLI 0.177.4
  `skills/list` from the local `app-server` lists one `quick-check` skill.
  Run `loop/install.sh --codex --alias=quick-check`. It exits 0 and creates
  `~/.agents/skills/quick-check/SKILL.md`. The same local call lists two
  enabled skills named `quick-check` and no load errors.
- Expected: Refuse the alias with `Next:`, leave the files unchanged,
  and keep the one skill the agent already loads.

## Verified claims

- Round 04 D1: A probe refused `rename` and `batch` with exit 1 and
  `Next:` and did not change the home. Both names are in the Claude Code
  commands reference; its command table names were checked against
  `CLAUDE_BUILTINS`. The same refusal checks passed in
  `loop_install_alias_refuses_bad_names_without_changes`.
- Round 04 D2: Probes got exit 1 and `Next:` for all four active roots
  in the decision; home and project files stayed the same. A name in a
  different project did not block install. The tests at
  `tests/cli.rs:26293-26296` and `tests/cli.rs:26340-26365` passed.
- Round 04 D3: A probe used a local release and a completion symlink
  to a directory with a file. A late conflict gave exit 1 and `Next:`
  and preserved the link, target tree, and earlier install. No staging
  files stayed. `release_install_alias_late_refusal_keeps_old_state`
  also passed.
- Round 04 D4: A probe with neither program on `PATH` removed both stale
  links and did not make the missing target. A second uninstall worked.
  `loop_install_uninstall_without_blt_on_path_from_checkout` passed,
  including the before and after tree checks.
- The alias text names `/blt-loop`, passes the same arguments, and
  points to `../blt-loop/SKILL.md`. The test at
  `tests/cli.rs:25883-26065` checks the text, tool list, all four install
  roots, refresh, and removal. The no-alias install tests passed.
  `README.md` and `loop/README.md` name the option.
- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets
  --quiet -- -D warnings`, both `sh -n` checks, and `git diff --check`
  passed. `cargo test --locked --quiet` and
  `cargo +1.89 test --locked --quiet` each passed: 14 lib, 47 loop,
  504 CLI (1 ignored), and 22 prompt tests. `pwsh` was on `PATH`.
- No mutants: the changed parts of D1 to D4 were each checked by a
  probe. The alias text and README do not need mutants. The handoff has
  no contract notes, and no other auditor reports were present.

## Not verified

- Native Windows PowerShell 5.1, macOS, and Windows install runs were not
  tested. No live model was used to check how it follows the alias text.
