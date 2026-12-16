# Audit: B157, round 04 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff 54f3b9cf64f6 untracked f807a170e7dd`. I read the diff from the branch base and the new `src/loop/skill.rs`. All probes ran in fresh directories under `tmp/`; release probes used a local archive. `git status --short` showed no code changes from the probes.

## Findings

### lead-1 (P1) The installer accepts reserved Claude Code names

- Kind: normal use
- Where: `src/loop/skill.rs:12-56`, `510-512`.
- Problem: Claude Code has the built-in `/rename` and the bundled skill `/batch`. The installer accepts both names.
- Reproduce: In a fresh home for each run, run `loop/install.sh --claude --alias=rename` and `loop/install.sh --claude --alias=batch`. Both exit 0 and create the alias with no `Next:` line. Claude Code's [commands reference](https://code.claude.com/docs/en/commands) lists both.
- Expected: Refuse each name with `Next:` before writing any files.

### lead-2 (P1) The installer misses active skill roots

- Kind: normal use
- Where: `src/loop/skill.rs:428-487`, `529-534`.
- Problem: The check misses project skills for Claude Code and Antigravity with their own install flags. It also misses active Devin imports from GitHub Copilot and Cursor in the cases below.
- Reproduce: From a fresh project, add a valid `SKILL.md` under `.claude/skills/claude-local`, `.agents/skills/agy-local`, and `.github/skills/github-local`. In the test home, add `~/.cursor/skills/cursor-global/SKILL.md`. Run `loop/install.sh --claude --alias=claude-local`, `--agy --alias=agy-local`, and `--codex` with `--alias=github-local` and `--alias=cursor-global`. Each exits 0 and writes a second skill with that name. Claude Code's [skill docs](https://code.claude.com/docs/en/skills) and `loop/README.md:705-711` name the respective project roots. In the probe, `devin skills list` listed both Devin imports.
- Expected: Refuse each name with `Next:` and change no files. Keep the check limited to skill roots the selected agents use.

### lead-3 (P1) A late alias refusal can leave a completion file behind

- Kind: forced failure
- Where: `install.sh:70-95`, `240-248`, `274-288`.
- Problem: When a completion path is a symlink to a directory, `mv` puts the staged file inside that directory. Rollback puts the symlink back but does not remove the file from its target.
- Reproduce: Use the local archive and late conflict from `release_install_alias_late_refusal_keeps_old_state`. Before the second install, replace `~/.local/share/bash-completion/completions/blt` with a symlink to an empty directory. The run exits 1 with `Next:`, and the symlink stays, but the directory now has `.blt-completion.<pid>`.
- Expected: The late refusal leaves the old link and its target unchanged, with no staged file left behind.

### lead-4 (P1) A no-alias uninstall can leave a stale skill link

- Kind: normal use
- Where: `loop/install.sh:124-181`, `219-235`; base `loop/install.sh:26-40`, `125-135`.
- Problem: When the only skill is a broken symlink and no `blt` or `blt-loop` is on `PATH`, the new fallback only removes the command link. It exits 0, but leaves the skill symlink. The base removes both.
- Reproduce: In a fresh home, make `~/.claude/skills/blt-loop` a symlink to a missing directory and link `~/.local/bin/blt-loop` to its `bin/loop`. With neither program on `PATH`, run `loop/install.sh --claude --uninstall`. Compare with the same setup on the base script.
- Expected: Both links are gone, the missing target stays missing, and the command exits 0. A second run also exits 0.

## Verified claims

- Round 03 D1: `tests/cli.rs:24923-24984` checks both old release links, the old files, the command link, the skills and the foreign skill. A local release probe checked the same rollback; an injected `cp` failure also stopped before any install files changed. The completion link case fails; see `lead-3`.
- Round 03 D2: `tests/cli.rs:26566-26597` checks refusal of `loop`, removal and an unchanged tree on the second uninstall. The repeat no-`blt` probe exits 0 and changes no files. A stale link takes the same fallback but is not removed; see `lead-4`.
- Round 03 D3: `tests/cli.rs:26070-26082`, `26109-26113` checks exit 1, `Next:`, Devin and no writes. The `--codex --alias=goal` probe agrees.
- Round 03 D4: `tests/cli.rs:26239-26282` checks refusals for the active project and Windsurf, unchanged trees and acceptance of a name from a different project. The probe refused `team-tool` and `global-tool` before writes. Other roots are missed; see `lead-2`.
- Alias files and old install: `tests/cli.rs:25865-25959`, `25962-26048` checks the file text, equal `allowed-tools`, refresh, rename and removal. A probe checked the four roots, only `blt-loop` on the first no-alias install, the relative path and argument text, refresh without the flag, rename and removal.
- `README.md:157-167` and `loop/README.md:713-725` name the option and explain update and removal. The usual skill name is still `blt-loop`. No contract note IDs were listed or missing.
- No mutants: probes cover the four prior decision points and the alias behavior. Text and README points need none.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, and `cargo +1.89 test --locked --quiet` exited 0. Each suite passed 586 tests and ignored one. Both shell syntax checks and `git diff --check` exited 0.

## Not verified

- Native Windows PowerShell 5.1 and Git Bash, and macOS. Run the installers on those platforms. In particular, check that Windows creates the command link with and without permission to create native symlinks.
- Live alias calls in the agents. The tests and probes check the skill text, argument placeholder and target path, not a model response.
