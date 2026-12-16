# Handoff: B157, round 02

## Summary

Alias name checks, alias file creation, refresh, removal, and the transactional skill and alias install now live in Rust (`src/loop/skill.rs`, hidden `__skill` command of `blt-loop`). The three install entry points call that logic. Updates, renames, removals, and uninstalls touch only the alias `SKILL.md` and remove the alias directory only when empty. Source errors, write failures, and late conflicts leave the earlier files in place and restore earlier changes; refused and failed installs keep foreign files. PowerShell refuses invalid and taken names before writing the installed files. Devin built-ins (including `copy`) and Devin global skill paths are checked. Uninstall with an alias validates the alias first. Tests cover no extra alias without the option and no release writes for a refused foreign skill.

## Changes

- `src/loop/skill.rs`: Rust alias validation, alias content, source checks, transactional staging and commit with rollback, alias refresh/removal, uninstall, and unit tests for name rules and late conflict rollback.
- `src/loop/main.rs`: internal `__skill` dispatch for `check`, `install`, `remove-alias`, and `uninstall`.
- `loop/install.sh`: removed shell alias logic and skill/alias file writing; resolves the binary, calls `blt-loop __skill` for install, uninstall, and remove-alias, and keeps link and message logic.
- `install.sh`, `install.ps1`: removed shell and PowerShell name checks; validate through the extracted `blt-loop __skill check` before writing installed files. PowerShell keeps the `-Alias` option in the printed `Next:` command.
- `tests/cli.rs`: extended alias, no-alias, refusal, and release tests; added failure, late conflict, and PowerShell installer tests.
- `README.md`, `loop/README.md`: already named the alias option and behavior in round 01; no text changes in this round.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: keep files next to the alias `SKILL.md` through reinstall, rename, `--remove-alias`, and `--uninstall`; remove alias dir only when empty | `loop_install_alias_files_and_removal` (tests/cli.rs:25684): notes at 25777, 25834, 25860 stay through install refresh, rename (`bl` dir stays without `SKILL.md`), `--remove-alias` (`short` dirs stay with notes), and `--uninstall`. Rust only moves/removes `SKILL.md` and calls `remove_dir` on alias dirs. |
| D2: missing, unreadable, and empty source `SKILL.md` leave earlier files and retry succeeds | `loop_install_alias_install_failures_keep_old_files` (tests/cli.rs:25989): removes, empties, and chmods 000 `SKILL.md` on a loop source copy; each exits nonzero, prints a `SKILL.md` error, and keeps `tree_bytes_b23` equal; restoring the source and retrying with `--alias=short` succeeds. Implemented in `load_source` (src/loop/skill.rs:599) before any write. |
| D2: failure while writing a new alias leaves old files and keeps the foreign file; retry succeeds | Same test (tests/cli.rs:25989): makes `.agents/skills/next` read-only with `keep.txt`; `--alias=next` exits nonzero with `refusing to install blt-loop`, tree equal, old `short` alias intact, `keep.txt` intact, no `next/SKILL.md` or Claude `next`; after chmod retry succeeds and keeps `keep.txt`. |
| D2: foreign alias placed after the first check is refused with rollback, foreign file kept | `loop_install_alias_late_conflict_rolls_back` (tests/cli.rs:26114): watcher places `.agents/skills/late/SKILL.md` after staging starts; install exits 1 with `refusing alias "late"` and `Next:`, old files are restored, tree equals old tree plus the foreign file. Also deterministic unit test `a_late_conflict_restores_earlier_roots_and_keeps_the_foreign_file` (src/loop/skill.rs:1607). |
| D3: PowerShell refuses empty, uppercase, line-break, built-in, and taken names before writes with `Next:` | `powershell_install_script_validates_alias_before_writes` (tests/cli.rs:26185): runs `install.ps1` with pwsh 7.6.4 against a local HTTP release fixture and zip; each refused name exits 1, prints `refusing alias` and `Next:`, keeps `home` and `bin` (including existing `blt.exe`) unchanged. |
| D3: valid Windows alias goes to Git Bash; uninstall without alias still works | Same PowerShell test: `-Alias bl` prints `Next: sh '...' --alias='bl'` and writes `blt.exe` and `loop/install.sh`. `--uninstall --alias=loop` (default and `--claude`) exits 1 with `Next:` and unchanged tree in `loop_install_alias_refuses_bad_names_without_changes` (tests/cli.rs:25898, lines 25978-25981). Existing `loop_install_and_uninstall` (tests/cli.rs:25328) covers uninstall without alias. |
| D4: Devin `copy` and global skill paths are refused with `Next:` and no writes | `loop_install_alias_refuses_bad_names_without_changes` (tests/cli.rs:25898): `--codex --alias=copy` refused as Devin built-in (line 25944); foreign `devin-other` in `.config/devin/skills` (line 25954) and `cognition-other` in `.config/cognition/skills` (line 25962) refused as another installed skill; `tree_bytes_b23` unchanged. Devin list in `DEVIN_BUILTINS` (src/loop/skill.rs:83); paths checked in `validate_alias` (src/loop/skill.rs:417). |
| D5: alias behavior in Rust, all three installer entry points use it | New Rust module `src/loop/skill.rs` with `validate_alias`, `install`, `remove_aliases`, `uninstall`; `src/loop/main.rs` dispatches `__skill`. `loop/install.sh:162,173,195`, `install.sh:122`, `install.ps1:82` call `__skill`. Existing alias tests (tests/cli.rs:25684, 25898) cover four agents, argument text, `allowed-tools`, update, removal, and refusal through the Rust path. |
| D6: no new alias without the option; release install refused for a foreign skill writes nothing | `release_scripts_trust_only_published_checksums` (tests/cli.rs:24408): foreign `other` in `.claude/skills` makes `install.sh --alias other` exit 1 with `Next:`, `!bin.exists()`, and unchanged `home` tree (lines 24498-24512); `no_extra_alias` checks each skill root has only `blt-loop` after first and repeated no-alias installs (lines 24566, 24576). `loop_install_and_uninstall` (tests/cli.rs:25328, lines 25432-25442) checks each skill root has only `blt-loop` after no-alias install. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 lib tests, 47 blt-loop tests, 498 cli tests passed (1 ignored), 22 loop prompt tests passed.
- `cargo +1.89 test --locked --quiet`: exit 0; same counts.
- `sh -n loop/install.sh`, `sh -n install.sh`, `git diff --check`: exit 0.
- Not run: native Windows PowerShell 5.1, macOS or Windows install runs; live model call of an alias skill.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b157
Branch: b157-install-a-local-alias-for-the-blt-loop-skill
Fingerprint: HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff feee71638d5a untracked d50fec6cafd9
