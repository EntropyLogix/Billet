# Audit: B94, round 02 (2)

## Verdict

no findings

## Code state

`blt-loop audit B94 --extra 2` printed `Code: matches the handoff (HEAD bc729b03a4a4 diff 066cf8504266 untracked 9ef705f60440)`. I read the worktree `/config/workspace/Billet-b94` as a diff against `main` (`git diff`, `git status --short`): 8 changed files and the new `.gitattributes`.

## Findings

None.

## Verified claims

Previous decision (round 01):

- C1 (P1) done. `.gitattributes` is `loop/** text eol=lf`. Probe: a clone of the worktree with `.gitattributes` committed, then `git -c core.autocrlf=true clone` of it: `git ls-files --eol loop/install.sh loop/bin/loop loop/SKILL.md` gives `i/lf w/lf attr/text eol=lf`, and `grep -rlI $'\r' loop` finds 0 files. The same clone without the file has 30 files with CR. Workflow check (`release.yml:103-105`, `shell: pwsh`): I ran its two lines in `pwsh` on a `dist/a/loop` from the CRLF clone (exit 1, `CR in …/install.sh`) and on a `dist/b/loop` with LF (exit 0).
- C2 (P2) done. The test runs `install.sh` with a `PATH` of symlinks without `blt` (`tests/cli.rs`, `tools`). Mutant M6 (remove `PATH="$dir:$PATH" `): the test fails at `tests/cli.rs:19170`.
- C3 (P2) done. Read: before the failure loop the test copies `loop/` back, packs again, checks `tar -tzf` lists `/loop/install.sh`, and writes the new `good`; the loop still checks exit 1, the message, no `other-bin`, no `HOME` (`tests/cli.rs:19366-19389`).
- C4 (P3) done. Mutant M8 (`rm -rf "$share/loop"` replaced with `:`): fails at `tests/cli.rs:19197`. Mutant M9 (`if true`): fails at `tests/cli.rs:19298`.

Contract points:

- 1: `release.yml:92` copies `loop` with `cp -R`; `release.yml:103` with `Copy-Item -Recurse`. `git ls-files -s` gives `100755` for `loop/install.sh` and `loop/bin/loop`; a `tar -czf` of a `cp -R` copy keeps `-rwxr-xr-x` (probe). `SHA256SUMS` step not changed (diff).
- 2: test plus mutants (below), and probes with a local `file://` release: relative `--dir rb` (exit 0, `rb/blt-loop` links to the Claude skill, `blt-loop flow` runs); `--dir` with a space that is on `PATH` (no PATH line, success is the last line); no `jq` on `PATH` (exit 0, `loop/install.sh` says `blt-loop needs on PATH: jq`, last line `Next: ~/.local/share/blt/loop/install.sh`, copy stays). `usage` names `--no-loop` (diff).
- 3: formula diff read; the test checks `pkgshare.install "loop"`, both `caveats` lines and the `test` line (`tests/cli.rs`, formula part). Text, no mutant.
- 4: probe of `install.ps1` in `pwsh` 7 on Linux with a local HTTP release made by `Compress-Archive`, and `-Dir "…/it's dir"`: default run prints the `installed blt` line, the Git Bash line and `Next: sh '…/it'\''s dir/loop/install.sh'`, exit 0, and an old `loop/stale` is gone, no `.loop-*` left; `-NoLoop`: only `blt.exe`, no lines; an archive without `loop` (9.9.8): last line `blt 9.9.8 has no blt-loop; …`, the old `loop/keep` stays, exit 0; old archive with `-NoLoop`: no such line.
- 5: diffs of README, `loop/README.md`, `site/index.html` read. "Optional" text gone (`grep` for `optional-blt-loop`, `Optional: blt-loop`, `optional review`: none). Link probe: every `](#…)` in README has a heading; every `href="#…"` in the site has an `id`; `loop/README.md` links `#the-loop`, `#roles-from-words`, `#role-details` exist. The zip sentence names `loop/` (`README.md:134-135`). The Windows text (jq, `refusing to replace`, remove `~/.local/bin/blt-loop`, WSL) is in both README files. Basic English: no problem found in the changed text.
- 6: every bullet has an assertion in `release_scripts_trust_only_published_checksums` (read).
- 7: `git diff --stat -- loop/install.sh loop/bin/loop src` is empty. Gates in the worktree: `cargo fmt --check` exit 0; `cargo clippy -q --all-targets -- -D warnings` exit 0; `cargo test -q` 215 passed, 0 failed.

Mutants (in a copy in `tmp/`, only `release_scripts_trust_only_published_checksums` run; all caught):

| Mutant in `install.sh` | Fails at |
| --- | --- |
| `--no-loop` ignored (`loop=yes`) | `tests/cli.rs:19250` |
| `Next:` line on success (`if PATH=…`) | `tests/cli.rs:19175` |
| `exit 1` after the `Next:` line | `tests/cli.rs:19269` |
| old-archive line printed also with `--no-loop` | `tests/cli.rs:19344` |
| no `'\''` in `--bin='DIR'` | `tests/cli.rs:19311` |
| `~/.local/share/blt` made before the old-archive check | `tests/cli.rs:19339` |
| `--bin=$dir` not passed | `tests/cli.rs:19191` |
| PATH line removed | `tests/cli.rs:19169` |
| M6, M8, M9 | 19170, 19197, 19298 |

No mutant for: point 1, 3, 4 and 5 (workflow, formula text, `install.ps1` and documents are not run by tests; checked by probes and reading).

## Not verified

- A real Windows run: `actions/checkout` with `.gitattributes`, `Compress-Archive` on NTFS, and `sh 'C:/…/install.sh'` in Git Bash. Would confirm: a release job run and a Git Bash run.
- Homebrew: `brew install` and `brew test` of the formula (exec bit in `pkgshare`), and `brew audit` of `caveats`. Would confirm: a run on a machine with Homebrew.
- macOS (`cp -R`, `tar` of BSD): not run here.
