# Handoff: B157, round 04

## Summary

Late alias refusal now keeps symlinks for the release binary and release copy. A backup failure stops before replacing old files. A no-alias uninstall with no binary on PATH exits 0 on a repeat. Devin refuses `goal`, current-project skills and the active Windsurf global skill root. Tests cover all four fixes.

## Changes

- `install.sh`: back up and restore symlinks without dereferencing them, and fail before replacing old files when a backup fails.
- `loop/install.sh`: return a status from `resolve_removal_binary`; with no alias and no binary, uninstall runs link cleanup and exits 0.
- `src/loop/skill.rs`: add `goal` to Devin built-ins; add current-project skill roots and the active Windsurf global skill root to Devin conflict checks.
- `tests/cli.rs`: add symlink late-refusal checks, `goal` refusal, Devin project and Windsurf skill refusals, and the second no-blt uninstall run.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: late alias refusal keeps old links, old files, command link, skills, and foreign skill; backup failure stops before replacement | `release_install_alias_late_refusal_keeps_old_state` (tests/cli.rs:24840): moves the old `blt` and release copy to targets and replaces both with symlinks (lines 24923-24935), then `--alias late` exits 1 with `refusing alias "late"` and `Next:`. It checks both link targets, old binary bytes, marker file, command link, skills, foreign skill, and both trees (lines 24945-24980). `backup_path` uses `fail` on copy errors before any replacement (`install.sh:52-68`, `229-234`); `restore_backup` preserves symlinks on rollback (`install.sh:70-110`). Backup-failure path read in code, not separately tested. |
| D2: repeat no-alias uninstall without `blt` on PATH exits 0 and changes no files | `loop_install_uninstall_without_blt_on_path_from_checkout` (tests/cli.rs:26537): installs with `--alias=bl`, removes `blt` and `blt-loop` from PATH, checks the rejected alias uninstall, uninstalls once, then runs `--claude --uninstall` again and asserts exit 0 and equal home tree (lines 26590-26597). `resolve_removal_binary` returns 1 when no binary is found; uninstall with no alias still runs `link_command` and exits 0 (`loop/install.sh:136-181`, `219-235`). |
| D3: Devin built-in `goal` is refused without writes | `loop_install_alias_refuses_bad_names_without_changes` (tests/cli.rs:26053): `refuse` runs `--codex --alias=goal`, checks exit 1, `refusing alias`, `Next:`, and equal home tree (lines 26109-26114). `DEVIN_BUILTINS` includes `goal` (`src/loop/skill.rs:109`). |
| D4: skills in the current Devin project and active Windsurf global root are refused without writes | `loop_install_alias_refuses_devin_project_and_windsurf_skill` (tests/cli.rs:26204): in a git project with `.agents/skills/team-tool/SKILL.md` and home with `~/.codeium/windsurf/skills/global-tool/SKILL.md`, each alias exits 1 with `refusing alias`, `another installed skill`, and `Next:`, with unchanged home and project trees and unchanged foreign skills. An unrelated sibling project's `other-tool` is not refused and its tree stays equal (lines 26271-26282). Roots come from `project_root` and `windsurf_skills` in `conflict_roots` (`src/loop/skill.rs:428-480`). |
| Contract notes | None. |
| README gate and checks | See below. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 lib, 47 blt-loop, 503 cli passed (1 ignored of 504), 22 loop prompt tests passed.
- `cargo +1.89 test --locked --quiet`: exit 0; same counts.
- `sh -n install.sh`, `sh -n loop/install.sh`, `git diff --check`: exit 0.
- Not run: native Windows PowerShell 5.1, macOS or Windows install runs; live model call of an alias skill.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b157
Branch: b157-install-a-local-alias-for-the-blt-loop-skill
Fingerprint: HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff 54f3b9cf64f6 untracked f807a170e7dd
