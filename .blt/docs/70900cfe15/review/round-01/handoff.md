# Handoff: B157, round 01

## Summary

The installers now take an optional alias name and install a small second skill next to `blt-loop` for every selected agent. The alias skill has the same `allowed-tools` and sends the call to `/blt-loop` with the same arguments. Invalid, built-in, and foreign-skill names are refused before any file changes. Install updates keep an existing alias current, `--remove-alias` removes it, and `--uninstall` removes it with the skill. Without an alias the install is as before.

## Changes

- `loop/install.sh`: `--alias=NAME` / `--alias NAME` creates `<skills>/<NAME>/SKILL.md` for Claude Code, Codex and Devin, Antigravity CLI, and Antigravity 2.0. The file has the same `allowed-tools` line as the installed `blt-loop/SKILL.md`, says a call of the alias is a call of `/blt-loop` with the same arguments, reads `../blt-loop/SKILL.md`, and passes `$ARGUMENTS`. The installer refuses invalid skill names, `blt-loop`, built-in command names of the selected agents, and names of other installed skills; the refusal prints a `Next:` line and exits 1 before writing. A later install rewrites an existing alias, refreshes it when no alias option is given, and removes an old alias of ours when the name changes. `--remove-alias` removes aliases only; `--uninstall` removes aliases with `blt-loop`.
- `install.sh`: accepts `--alias NAME` and `--alias=NAME`, validates the name and conflicts before downloading or writing, passes the alias to `loop/install.sh`, and includes it in the `Next:` line when the skill install fails.
- `install.ps1`: accepts `-Alias NAME`, refuses invalid or built-in names, and adds `--alias='NAME'` to the printed `Next:` command.
- `README.md`, `loop/README.md`: name `--alias NAME`, the alias skill behavior, refusals, update, `--remove-alias`, and `--uninstall`.
- `tests/cli.rs`: `loop_install_alias_files_and_removal` and `loop_install_alias_refuses_bad_names_without_changes`; the release installer test checks alias forwarding and refusal without changes.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Installs an alias skill next to blt-loop for each agent, with the same allowed-tools and text that sends the call to blt-loop with the same arguments | `loop_install_alias_files_and_removal` (tests/cli.rs:25625) runs `loop/install.sh --alias bl` with `CLAUDE_CONFIG_DIR` set. It checks all four skill roots: only `SKILL.md`, `name: bl`, the same `allowed-tools` line as `blt-loop/SKILL.md`, `description`, the exact `/blt-loop` same-arguments sentence, `Read \`../blt-loop/SKILL.md\` and follow it.`, `Arguments: $ARGUMENTS`, and the custom Claude path. |
| Update keeps the alias up to date, changing the alias removes the old one | Same test: edits the alias `allowed-tools`, reruns with `--alias=bl` and then without an alias; both restore the original bytes. Runs `--alias=short`; checks `short` for all agents and `bl` is gone. |
| A way to remove the alias exists | Same test: `--remove-alias --claude` removes only the Claude alias and keeps `blt-loop`; `--remove-alias` removes the rest; `--uninstall --claude` removes the Claude skill and alias; `--uninstall` removes the remaining skills and aliases. |
| Refused names change no files and print a `Next:` line | `loop_install_alias_refuses_bad_names_without_changes` (tests/cli.rs:25798) checks empty, uppercase, underscore, dot, leading/trailing/double hyphen, space, slash, 65 characters, `blt-loop`, `loop` (Claude built-in), `review` (Codex built-in), and another installed skill. Each exits 1, prints `refusing alias` and a line starting `Next: `, and keeps the `tree_bytes_b23` snapshot equal. After a valid install, refused names still leave the tree equal. |
| Top-level installer accepts the alias, refuses bad names without files, and forwards it | `release_scripts_trust_only_published_checksums` (tests/cli.rs:24541) checks `install.sh --alias loop` exits 1 with `Next:` and no `home`; a successful `--alias=bl` creates all four alias files. |
| With no alias the install is as before | Existing `loop_install_and_uninstall`, `loop_install_checks_the_blt_loop_next_to_blt`, `loop_install_places_each_skill_where_config_looks`, `loop_install_warns_when_gh_is_missing`, and release installer tests pass unchanged. Full suite result below. |
| README names the option | `grep -n -- "--alias" README.md loop/README.md` lists the option and behavior in both files. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked`: exit 0; 14 lib tests, 45 blt-loop tests, 495 cli tests passed (1 ignored), 22 loop prompt tests passed.
- `cargo +1.89 test --locked --quiet`: exit 0; same counts.
- `sh -n loop/install.sh`, `sh -n install.sh`, `git diff --check`: exit 0.
- Not run: a live Windows PowerShell run of `install.ps1`; the `install.ps1` diff was read only.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b157
Branch: b157-install-a-local-alias-for-the-blt-loop-skill
Fingerprint: HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff 50d0576a0d95 untracked e69de29bb2d1
