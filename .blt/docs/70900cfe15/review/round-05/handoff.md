# Handoff: B157, round 05

## Summary

Refuse Claude Code's reserved names, check the active project and Devin skill roots, keep completion symlinks and their targets unchanged on late refusal, and remove a stale skill link without a binary. Tests cover all four fixes.

## Changes

- `src/loop/skill.rs`: expand `CLAUDE_BUILTINS` to the current Claude Code commands reference, including bundled skills and aliases, and keep the old names; add project Claude Code `.claude/skills` and Antigravity `.agents/skills` roots, plus active Devin project and global import roots.
- `install.sh`: unlink a completion symlink before moving the staged file, and remove the staged completion file in `cleanup`.
- `loop/install.sh`: add `remove_skill_without_binary` with the base skill checks for the no-alias, no-binary uninstall fallback.
- `tests/cli.rs`: cover `rename` and `batch`, the four active skill roots, a completion symlink to a directory on late refusal, and stale-link uninstall with repeat.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: `rename` and `batch` are refused with `Next:` and no writes | `tests/cli.rs:26115-26118` runs `--claude --alias=rename` and `--claude --alias=batch` through `refuse`, which checks exit 1, `refusing alias`, `Next:`, and equal home tree. `CLAUDE_BUILTINS` is checked against https://code.claude.com/docs/en/commands (`src/loop/skill.rs:12-166`, `631-633`). |
| D2: active project and Devin import roots are refused with `Next:` and no writes | `tests/cli.rs:26309-26383` (`loop_install_alias_refuses_active_project_and_cursor_skills`): project `.claude/skills/claude-local`, `.agents/skills/agy-local`, `.github/skills/github-local`, and home `~/.cursor/skills/cursor-global` each exit 1 with `refusing alias`, `another installed skill`, `Next:`, and equal home and project trees. Roots are built in `conflict_roots` (`src/loop/skill.rs:558-608`). The different-project test still passes (`tests/cli.rs:26293-26296`). |
| D3: a completion symlink to a directory keeps its link and target on late refusal | `tests/cli.rs:24935-24982` (`release_install_alias_late_refusal_keeps_old_state`): before the late-conflict install, bash completion is a symlink to an empty directory; after refusal it checks exit 1, `Next:`, the link target, the unchanged target tree, and no staged file (`completion_before.is_empty()` plus equal home tree). `install.sh:243-252` unlinks the symlink before `mv`; `cleanup` removes a staged file (`install.sh:115-124`). |
| D4: stale skill link and command link are removed without a binary, repeat exits 0 | `tests/cli.rs:26637-26722` (`loop_install_uninstall_without_blt_on_path_from_checkout`): with a dangling `~/.claude/skills/blt-loop` link and command link, and no `blt`/`blt-loop` on `PATH`, `--claude --uninstall` exits 0, removes both links, leaves the target missing, and changes no other files; the second run exits 0 with the same tree. `remove_skill_without_binary` (`loop/install.sh:136-151`) runs in the fallback (`250-256`). |
| Contract notes | None. |
| README gate and checks | See below. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 lib, 47 blt-loop, 504 cli passed (1 ignored of 505), 22 loop prompt tests passed.
- `cargo +1.89 test --locked --quiet`: exit 0; same counts.
- `sh -n install.sh`, `sh -n loop/install.sh`, `git diff --check`: exit 0.
- Not run: native Windows PowerShell 5.1, macOS or Windows install runs; live model call of an alias skill.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b157
Branch: b157-install-a-local-alias-for-the-blt-loop-skill
Fingerprint: HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff c84f415a5ff2 untracked d8fc6ef7feb7
