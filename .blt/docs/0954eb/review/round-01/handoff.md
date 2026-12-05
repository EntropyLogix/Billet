# Handoff: B94, round 01

## Summary

blt-loop is now installed by `install.sh` by default (`--no-loop` skips it). Release archives carry `loop/`. Homebrew and `install.ps1` put `loop` in place and print a `Next:` line. README, `loop/README.md` and the site are changed. `loop/install.sh`, `loop/bin/loop` and `src/` are not changed.

## Changes

- `.github/workflows/release.yml`: Unix step `cp -R licenses loop`; Windows step `Copy-Item loop ... -Recurse`.
- `install.sh`: `--no-loop`, `usage`; after the PATH line: old-archive line, or copy to `~/.local/share/blt/loop/` (staged, then moved) and run of its `install.sh --bin=DIR` with `DIR` first on `PATH`; on failure the `Next:` line (with quoted `--bin='DIR'` when `--dir` was given); exit 0.
- `install.ps1`: `-NoLoop`; copy of `loop` to `$Dir\loop` (staged, then moved), the two lines; old-archive line.
- `packaging/homebrew/formula.sh`: `pkgshare.install "loop"`, `caveats`, `test` check.
- `tests/cli.rs`: `release_scripts_trust_only_published_checksums` extended.
- `README.md`, `loop/README.md`, `site/index.html`: install blocks, details, heading `### blt-loop` (link `#optional-blt-loop` now `#blt-loop`), archive contents, Windows Git Bash notes (D7).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1 archives have `loop/` | `release.yml` diff, read only (workflow not run). `.tar.gz` modes: `cp -R` keeps them; not run. `SHA256SUMS` step is not changed. Not verified by run. |
| 2 default run, order, copies, link | `tests/cli.rs` `release_scripts_trust_only_published_checksums`: PATH hint found after the fish completion line and before `installed blt-loop for`; stdout ends with the `/agents:blt-loop` line (no extra line); `~/.local/share/blt/loop/install.sh` and `bin/loop` exist; four skill `SKILL.md` exist; `DIR/blt-loop` links to `~/.claude/skills/blt-loop/bin/loop`. Test passes. |
| 2 failed skill install | same test: a file `DIR/blt-loop`: exit 0, `blt` exists, output has `it is not a blt-loop link`, file kept, last line `Next: ~/.local/share/blt/loop/install.sh --bin='DIR'`, copy stays. A `DIR` with `'` gives `'\''` in the last line. |
| 2 old archive | same test: archive without `loop/`: exit 0, last line is the "has no blt-loop" line, `~/.local/share/blt` does not exist. With `--no-loop` that line is not printed. |
| 2 `--no-loop` | same test: only the two completion files under `HOME`; no `blt-loop` or `Next:` in stdout; no `DIR/blt-loop`. `usage` names it (`install.sh` read). |
| 2 checksum failures | same test (unchanged loop): exit 1, `DIR` and `HOME` not created. |
| 3 Homebrew | same test: formula has `pkgshare.install "loop"`, the two `caveats` lines, and the `assert_predicate` line. Ruby not available: the formula was not run in Homebrew. |
| 4 `install.ps1` | Read only; `Parser::ParseFile` with `pwsh` gives 0 errors. Not run (no test for it, out of scope). Not verified by run. |
| 5 docs | `grep -n "optional-blt-loop\|Optional: blt-loop"` on README, loop/README.md, site: no match left; the only link to the heading is `README.md:261` -> `#blt-loop`, and `### blt-loop` exists. Text read by me; no auditor yet. |
| 7 no change in `loop/install.sh`, `loop/bin/loop`, `src/` | `git status --short`: only the 8 files above are modified. |
| 7 gates | `cargo fmt --check` ok; `cargo clippy --all-targets -- -D warnings` ok; `cargo test`: 215 passed, 0 failed. |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --check`, `cargo clippy --all-targets -q -- -D warnings`, `cargo test -q` (215 passed).
- `pwsh` parse of `install.ps1`: 0 errors.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b94
Branch: b94-install-blt-loop-with-the-blt-installers
Fingerprint: HEAD bc729b03a4a409be97423758af03f4d63828e441 diff 23dc02201d1f untracked e69de29bb2d1
