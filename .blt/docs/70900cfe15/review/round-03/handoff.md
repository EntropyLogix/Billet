# Handoff: B157, round 03

## Summary

The release installer keeps the earlier files when an alias install is refused. PowerShell passes the alias through a file so Legacy and Standard argument passing check the same name. The command link is part of the Rust install rollback. Devin checks also read XDG_CONFIG_HOME and refuse `btw`. Uninstall from a checkout uses an installed blt-loop binary when `blt` is off PATH. Tests cover all six changes.

## Changes

- `install.sh`: save the earlier binary, completions, and release copy for alias installs, restore them on failure, keep the foreign skill, and exit nonzero with `Next:`; remove created directories on rollback.
- `install.ps1`: write the alias to a file in the work directory and pass `--alias-file` to the Rust check.
- `loop/install.sh`: pass `--bin-dir` to the Rust install, let Rust own the command link messages and transaction, and find an installed blt-loop binary for uninstall and remove-alias when `blt` is off PATH.
- `src/loop/skill.rs`: read `--alias-file`, add `btw` to Devin built-ins, check Devin global skill roots under XDG_CONFIG_HOME and `~/.config`, and commit or roll back the `blt-loop` command link in the install transaction.
- `tests/cli.rs`: add release late-refusal, Devin XDG, link-failure, and no-blt uninstall tests; extend refusal and PowerShell tests.
- `README.md`: state the alias failure behavior.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: late alias refusal keeps earlier release files, command link, skills, and foreign skill | `release_install_alias_late_refusal_keeps_old_state` (tests/cli.rs:24840): a fake `blt` writes `.agents/skills/late/SKILL.md` during `completion bash`, after the first check. `install.sh --alias late` exits 1 with `refusing alias "late"` and `Next:`, keeps `bin` tree, link target, home tree plus the foreign skill, and the old release marker. |
| D2: PowerShell checks the supplied alias in Legacy and Standard modes before writes | `powershell_install_script_validates_alias_before_writes` (tests/cli.rs:26483, lines 26627-26671): a runner script sets `$PSNativeCommandArgumentPassing` to `Legacy` and `Standard` and passes `"bl"` through an environment variable. Both exit 1 with `refusing alias` and `Next:` and keep home and bin trees. Valid `bl` in both modes prints `Next: sh '...' --alias='bl'` and writes the install. |
| D3: failed command link keeps old skill, alias, and link; retry succeeds | `loop_install_alias_link_failure_keeps_old_state` (tests/cli.rs:26372): after `--claude --alias=old`, a plain file at the new `--bin` path makes `--alias=new` exit 1 and leaves the home tree, link target, old skill, and old alias equal; the file stays. A retry with a valid path installs `new`, removes `old`, and makes the link. Rust `Tx::commit_link` (src/loop/skill.rs:1159) runs before `finalize` and rolls back with the skill transaction. |
| D4: custom XDG_CONFIG_HOME Devin and cognition skills are refused with no writes | `loop_install_alias_refuses_devin_xdg_skill` (tests/cli.rs:26126): foreign `devin/skills/taken` and `cognition/skills/cog-taken` under a custom XDG_CONFIG_HOME make `--codex --alias=taken` and `--codex --alias=cog-taken` exit 1 with `refusing alias`, `another installed skill`, and `Next:`; home stays absent and the XDG tree stays equal. Roots are read in `conflict_roots` (src/loop/skill.rs:427-451). |
| D5: Devin built-in `btw` is refused without writes | `loop_install_alias_refuses_bad_names_without_changes` (tests/cli.rs:26030, lines 26081-26085): `refuse` runs `--codex --alias=btw`, checks exit 1, `refusing alias`, `Next:`, and equal home tree. `DEVIN_BUILTINS` contains `btw` (src/loop/skill.rs:89). |
| D6: no-alias uninstall from a checkout works without `blt` on PATH; invalid alias still refuses | `loop_install_uninstall_without_blt_on_path_from_checkout` (tests/cli.rs:26426): installs from `loop/` with `--claude --alias=bl`, then uses a PATH of tool links without `blt` or `blt-loop`. `--uninstall --alias=loop` exits 1 with refusal and `Next:` and keeps the home tree; `--uninstall` exits 0, removes the skill, alias, and command link, and prints the removal lines. `resolve_removal_binary` (loop/install.sh:136-187) falls back to an installed skill binary. |
| Contract notes | None. |
| README gate and checks | See below. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 lib, 47 blt-loop, 502 cli (1 ignored), 22 loop prompt tests passed.
- `cargo +1.89 test --locked --quiet`: exit 0; same counts.
- `sh -n install.sh`, `sh -n loop/install.sh`, `git diff --check`: exit 0.
- Not run: native Windows PowerShell 5.1, macOS or Windows install runs; live model call of an alias skill.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b157
Branch: b157-install-a-local-alias-for-the-blt-loop-skill
Fingerprint: HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff 0207bf95d148 untracked 3ac11044e7cc
