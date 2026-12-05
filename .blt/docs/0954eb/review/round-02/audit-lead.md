# Audit: B94, round 02 (lead)

## Verdict

no findings

## Code state

`blt-loop audit B94`: `Code: matches the handoff (HEAD bc729b03a4a409be97423758af03f4d63828e441 diff 066cf8504266 untracked 9ef705f60440)`. Audited in `/config/workspace/Billet-b94`. `git status --short`: the 8 files of round 01 and the new `.gitattributes`; at the end of the audit the same. The header has no `Contract notes:` IDs; the handoff says "None in the header".

## Findings

None.

## Verified claims

Gates, run by me in the worktree: `cargo fmt --check` exit 0; `cargo clippy -q --all-targets -- -D warnings` exit 0; `cargo test -q`: 215 passed, 0 failed.

Previous decision (round 01):

- C1 (P1) done. `.gitattributes` is `loop/** text eol=lf`. Probe: a repository with `loop/` and `.gitattributes` committed, then `git -c core.autocrlf=true clone`: `git ls-files --eol loop/install.sh loop/bin/loop` gives `i/lf w/lf attr/text eol=lf`; `grep -rlI $'\r' loop` finds 0 files. `git ls-files loop | xargs file`: every file is text, so `text` changes no binary file; `git ls-files --eol loop`: all `i/lf`. Workflow check read (`release.yml:104-105`): it fails the job on a byte 13 under `dist/$name/loop` (with the `pwsh` default `$ErrorActionPreference = 'stop'` of Actions, `Write-Error` stops at the first file; the job fails in both cases). Report 2 ran it in `pwsh`.
- C2 (P2) done. Test diff read: `install` runs with `PATH` = a directory of symlinks to the host tools without `blt`. Mutant M6 (remove `PATH="$dir:$PATH" `): fails at `tests/cli.rs:19170`.
- C3 (P2) done. Read: before the failure loop, `loop/` is copied back, packed again, `tar -tzf` must list `/loop/install.sh`, `good` is new; the loop checks exit 1, the message, no `DIR`, no `HOME`.
- C4 (P3) done. M8 (`rm -rf "$share/loop"` replaced with `:`): fails at `tests/cli.rs:19197`. M9 (`if true`): fails at `tests/cli.rs:19298`.

Contract points:

- 1: diff read: `cp -R licenses loop` (Unix), `Copy-Item loop … -Recurse` and the CR check (Windows); `SHA256SUMS` step not changed. Probe: `cp -R` and `tar -czf` keep `loop/install.sh` executable (the probe runs below run it from the extracted archive).
- 2: test, mutants (below) and probes with a local `file://` release, temporary `HOME`, no `CLAUDE_CONFIG_DIR`, a `PATH` without `blt`:
  - `cat install.sh | sh -s -- --version 9.9.7 --dir B` over an older install from a clone (`loop/install.sh --bin=B`): exit 0; order `installed blt`, two completion lines, `add B to PATH to run blt`, the skill lines, last the `(Devin)` line; `B/blt-loop` links to `~/.claude/skills/blt-loop/bin/loop`; `blt-loop flow` exit 0.
  - `--no-loop` with an older `~/.local/share/blt/loop/keep`: the file stays, last line is the PATH line.
  - `~/.local/share/blt/loop/install.sh --uninstall --bin=B` from the copy: removes the four skills and the link, exit 0 (same as from a clone).
- 3: formula diff read; test checks `pkgshare.install "loop"`, both `caveats` lines, the `test` line. Text, no mutant.
- 4: `install.ps1` diff read: `-NoLoop`; old archive prints the "has no blt-loop" line and writes no `loop`; copy staged then moved; `\` to `/` before `'` to `'\''`; two lines after `installed blt …`. Not run by me; report 2 ran it in `pwsh`.
- 5: diffs of `README.md`, `loop/README.md`, `site/index.html` read: "Optional" text gone, `#optional-blt-loop` now `#blt-loop` (heading `### blt-loop` exists), zip sentence names `loop/`, Windows text (jq, `refusing to replace`, remove `~/.local/bin/blt-loop`, WSL) in both README files, `git clone` stays as one more way. Basic English: no problem found.
- 6: each bullet has an assertion in `release_scripts_trust_only_published_checksums` (read). The test is `#[cfg(unix)]`, so the Windows CI job does not run it.
- 7: `git status --short` shows no change in `loop/install.sh`, `loop/bin/loop`, `src/`.

Mutants (in a copy of the worktree in a temporary directory, own `CARGO_TARGET_DIR`, only `release_scripts_trust_only_published_checksums` run; all caught):

| Mutant in `install.sh` | Fails at |
| --- | --- |
| M6, M8, M9 of the handoff | `tests/cli.rs:19170`, `:19197`, `:19298` |
| skill output dropped (`>/dev/null`) | `tests/cli.rs:19170` |
| `Next:` line to stderr | `tests/cli.rs:19279` |
| PATH hint checked after `DIR` is put on `PATH` | `tests/cli.rs:19169` |
| `--no-loop` check after the old-archive check | `tests/cli.rs:19344` |

Report 2 ran eight more mutants of point 2, all caught; not run again. No mutants for points 1, 3, 4, 5: workflow, formula text, PowerShell and documents, checked by reading and probes.

## Not verified

- A real release run on `windows-latest` (checkout with `.gitattributes`, the CR check, `Compress-Archive`) and `sh 'C:/…/install.sh'` in Git Bash: no Windows machine. Would confirm: a release trial run.
- Homebrew (`pkgshare` modes, `brew audit` of `caveats`): no `brew`.
- macOS CI run of the test (`jq` on `macos-latest`, BSD `cp`, `sed`, `tar`): not run here. Would confirm: the `ci.yml` macOS job.
