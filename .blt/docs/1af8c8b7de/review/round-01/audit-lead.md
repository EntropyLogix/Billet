# Audit: B154, round 01 (lead)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD b0fdab17, diff f2fed48e0b34, untracked 0c1fed912ef1). No other auditor reports.

## Findings

### lead-1 (P3) blt.exe stays installed when the skill step fails

- Kind: forced failure
- Where: install.ps1, `blt.exe` copy (before the `__skill install` call)
- Problem: blt.exe is written first. If the skill install then fails, the script exits non-zero with `blt.exe` installed and no `blt-loop.exe`. Not all-or-nothing.
- Reproduce: read order in install.ps1. The failure path was not run (see Not verified).
- Expected: a note only. The contract does not ask for all or nothing; the old script had the same order. No change needed.

## Verified claims

- Contract: install.ps1 installs blt-loop.exe and the skill for all agents without Git Bash: `cargo test --locked powershell` passes (3 tests), with PATH set to an empty folder. The test checks the files in 5 skill folders (the 4 named agents plus OpenCode, as in install.sh).
- `-NoLoop` skips blt-loop: same test, second run, checks no blt-loop.exe and no agent folders.
- `blt-loop --version` equals `blt --version`: the test compares both outputs; `loop_version_flag_prints_the_package_version` passes.
- README, loop/README, site and notes v1.5.3 say Windows needs no Git Bash: read in the diff.
- Gates: `cargo fmt --all -- --check` pass; `cargo clippy --locked --all-targets -- -D warnings` pass. Full test suite: not rerun by me; the handoff reports it. The three tests above I ran.
- Mutants (copy in a temp dir, deleted after): drop `opencode` from `--agents` caught (tests/cli.rs:30311); `-NoLoop` ignored caught (tests/cli.rs:30400); public `--version` removed caught (tests/cli.rs:30414).
- First-round cases: missing or empty files, a damaged archive: the archive checksum is checked before writes (existing code, unchanged), not used here again. Parallel work, submodules, renames, long histories: not used here, because the installer does not touch git. Another OS, case-insensitive file system: checked only on Linux with pwsh; Windows is covered by CI. A run started again: the installer replaces files by temp file and move; the alias test run twice into the same dir (existing test).

## Not verified

- Real Windows CI run: no Windows runner here. The test is not gated by cfg and runs on windows-latest in ci.yml. The CI run confirms it.
- Failure in the skill step in the middle (lead-1): confirm by running the installer with a file in place of `~/.claude`.
