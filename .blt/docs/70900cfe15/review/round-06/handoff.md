# Handoff: B157, round 06

## Summary

Refuse a Codex alias name that matches the name in another skill's `SKILL.md`
in the active skill roots, including nested skill directories. All installers
use the shared Rust check.

## Changes

- `src/loop/skill.rs`: add `skill_file_name` to read the front matter `name`
  field with quoted values, inline comments, and directory fallback, and
  `skill_name_conflict` to scan the active conflict roots recursively.
  `validate_alias` refuses a match unless the directory is an installer alias.
  The current directory and symlink checks stay.
- `tests/cli.rs`: add `loop_install_alias_refuses_skill_name_from_skill_file`
  for `task-folder` with `name: quick-check` and nested quoted
  `name: "nested-check"`; it checks exit 1, `refusing alias`,
  `another installed skill`, `Next:`, and unchanged home and project trees.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: refuse the Codex skill name from `SKILL.md` in active roots with `Next:` and no file changes | `tests/cli.rs:26176-26243` (`loop_install_alias_refuses_skill_name_from_skill_file`) passes. It puts `name: quick-check` in `~/.agents/skills/task-folder/SKILL.md` and `name: "nested-check"` in `~/.agents/skills/group/nested/SKILL.md`, runs `loop/install.sh --codex --alias=quick-check` and `--alias=nested-check`, checks exit 1, `refusing alias`, `another installed skill`, `Next:`, and equal home and project trees. A manual probe of `--codex --alias=quick-check` exited 1 with `refusing alias "quick-check": it is another installed skill: .../task-folder` and `Next: ... --alias NAME`, changed no files, and Codex `skills/list` showed only the old `quick-check` skill. |
| D1: an installer-owned alias updates as before | Existing `loop_install_alias_files_and_removal` and `loop_install_alias_refuses_bad_names_without_changes` pass. `is_our_alias` directories are skipped by the name scan (`src/loop/skill.rs:581-589`). |
| D1: shared name check in all installers | `install.sh:222`, `install.ps1:83-89`, and `loop/install.sh:287-304` call the shared `__skill check`, `__skill install`, or `__skill uninstall` path; all alias checks call `validate_alias` in `src/loop/skill.rs:668-716`. |
| Contract notes | None. |
| README gates | See below. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 lib, 47 blt-loop, 505 cli passed (1 ignored of 506), 22 loop prompt tests passed.
- `cargo +1.89 test --locked --quiet`: exit 0; same counts.
- `sh -n install.sh`, `sh -n loop/install.sh`, `git diff --check`: exit 0.
- Manual probe: `loop/install.sh --codex --alias=quick-check` with `name: quick-check` in `task-folder` exited 1 with `Next:` and changed no files; Codex `skills/list` showed the old skill only.
- Not run: native Windows PowerShell 5.1, macOS or Windows install runs; live model call of an alias skill.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b157
Branch: b157-install-a-local-alias-for-the-blt-loop-skill
Fingerprint: HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff 2d85fa4c24cc untracked 5358bd08218f
