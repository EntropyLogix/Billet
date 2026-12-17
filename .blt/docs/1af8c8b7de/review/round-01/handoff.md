# Handoff: B154, round 01

## Summary

Implemented native Windows installation of blt-loop in `install.ps1`: it installs `blt-loop.exe` next to `blt.exe` and the skill for all agents through blt-loop's internal skill installer, without Git Bash. `-NoLoop` skips blt-loop. README, loop README, site and next release notes say Windows needs no Git Bash. Added public `blt-loop --version`.

## Changes

- `install.ps1`: runs `__skill check` for an alias before writes, then `__skill install` with `--agents=claude,codex,agy,opencode`, `--source`, `--binary`, `--binary-name=loop.exe`, `--version`, and the alias file when given; copies `blt-loop.exe` atomically into `$Dir`. No longer copies `$Dir\loop` or prints a Git Bash `Next:` line.
- `src/loop/main.rs`: `blt-loop --version` prints `blt-loop <version>` without the internal flag.
- `README.md`, `loop/README.md`, `site/index.html`: Windows PowerShell instructions say Windows needs no Git Bash; `-NoLoop` and `-Alias` stay described.
- `packaging/notes/v1.5.3.md`: new notes entry for the Windows install change.
- `tests/cli.rs`: updated the PowerShell alias test for the native install; added the no-Git-Bash Windows installer test, including `-NoLoop` and version comparison; added the `blt-loop --version` test.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `install.ps1` installs `blt-loop.exe` and the skill for all agents, in the same places as `loop/install.sh`, without Git Bash | `install.ps1:19-34` runs the internal skill tool; `install.ps1:129-160` calls `__skill install` with `--agents=claude,codex,agy,opencode` and copies `$Dir\blt-loop.exe`; `tests/cli.rs:30166` `powershell_install_script_installs_blt_loop_without_git_bash` runs `install.ps1` with `PATH` set to an empty folder, then checks `blt.exe`, `blt-loop.exe`, and `SKILL.md`, `README.md`, `agents/openai.yaml`, `VERSION`, `SOURCE`, `bin/loop.exe` in `.claude/skills`, `.agents/skills`, `.gemini/antigravity-cli/skills`, `.gemini/config/skills`, and `.config/opencode/skills` (`tests/cli.rs:30320-30359`); test passes locally with pwsh. |
| `--no-loop` / `-NoLoop` still skips blt-loop | `tests/cli.rs:30387-30405` checks `-NoLoop` installs `blt.exe` only, no `blt-loop.exe`, and no skill folders; passed. |
| README and release notes say Windows needs no Git Bash | `README.md:51-54,137-145`, `loop/README.md:898-913`, `site/index.html:299,314`, `packaging/notes/v1.5.3.md:1-5`; the installer test also asserts success output has no `Git Bash` or `Next:` (`tests/cli.rs:30317-30318`). |
| `blt-loop --version` matches `blt --version` | `src/loop/main.rs:175-181`; `tests/cli.rs:30361-30385` runs installed `blt.exe --version` and `blt-loop.exe --version` with `PATH` set to `$Dir` and compares the version text; `tests/cli.rs:30409` checks `blt-loop --version` directly. Both tests pass. |
| Windows CI run | Not verified here: this session has no Windows runner. The test is not cfg-gated and runs under `cargo test --locked` on Windows CI; it passes locally with pwsh. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked`: pass (14, 60, 635 with 634 passed and 1 ignored, 23).
- `cargo +1.89 test --locked`: pass (same counts).
- `cargo package --locked`: not run to completion; it refuses the uncommitted work tree (code stays uncommitted for the closer).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b154
Branch: b154-install-blt-loop-on-windows-without-git-bash
Fingerprint: HEAD b0fdab17a55134883943cb4a8f9f8e8cba02e23b diff f2fed48e0b34 untracked 0c1fed912ef1
Change: 42ba2d40b164783005183633ad92537550979d9a
Change base: b0fdab17a55134883943cb4a8f9f8e8cba02e23b
Change tree: ca01f5443b9355bae30d8dfef4b3d30a0ec6f85e
