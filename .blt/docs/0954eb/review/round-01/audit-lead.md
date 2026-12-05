# Audit: B94, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B94`: `Code: matches the handoff (HEAD bc729b03a4a409be97423758af03f4d63828e441 diff 23dc02201d1f untracked e69de29bb2d1)`. Audited in `/config/workspace/Billet-b94`. `git status --short`: only the 8 files of the handoff are changed. The header has no `Contract notes:` IDs; the handoff says "None in the header".

## Findings

### lead-1 (P1) The Windows archive gets `loop/` with CRLF line ends, so the printed `Next: sh '…/loop/install.sh'` fails

- Where: `.github/workflows/release.yml:100-103` (Windows package step: `Copy-Item loop "dist/$name/loop" -Recurse` from the checkout); the repository has no `.gitattributes` (`cat .gitattributes`: no such file; `git check-attr -a loop/install.sh loop/bin/loop`: no attributes).
- Problem: point 1 asks for a copy of the repository's `loop/` in the `.zip`, and point 4 prints a `Next:` line that runs `loop/install.sh` in Git Bash. The Windows job copies `loop` from its working tree. With `core.autocrlf=true` (the Git for Windows default, which the `windows-latest` runner uses) and no attribute for these files, the checkout has CRLF line ends. A CRLF `install.sh` does not run in `sh` or `bash`. So every Windows install from a release prints a `Next:` line that fails at once, and `bin/loop` in the skill has the same problem. Before this issue the `.zip` had no shell scripts, so this is new.
- Reproduce: `git -c core.autocrlf=true clone --no-local /config/workspace/Billet c`; `git ls-files --eol loop/install.sh loop/bin/loop` gives `i/lf w/crlf attr/`; `HOME=… sh c/loop/install.sh` gives `set: Illegal option -`, exit 2; `bash c/loop/install.sh` gives `set: -: invalid option` and `$'\r': command not found`.
- Expected: the `.zip` has `loop/install.sh`, `loop/bin/loop` and the other `loop/` files with LF line ends whatever the runner's `core.autocrlf` is, and the release job fails if a file under the staged `loop/` has a CR. A checkout with `core.autocrlf=true` shows LF in the working tree for `loop/` (`git ls-files --eol loop` gives `w/lf`), or the workflow does not depend on it.

### 2-1 (P2) accepted: the test does not prove that the skill run has `DIR` first on `PATH`

Reproduced: `which -a blt` gives `/config/.local/bin/blt` and `/config/.cargo/bin/blt`, so the test process `PATH` has a `blt`. A copy of `install.sh` with `PATH="$dir:$PATH" ` removed from line 136, run with the host `PATH`: exit 0, the output has `add …/b6 to PATH so that blt-loop runs as a command` before the last line, and still ends with the `(Devin)` line, so every assertion of the default run in `tests/cli.rs:19151-19180` holds. The same copy with `PATH=/usr/bin:/bin`: `blt-loop needs on PATH: blt`, last line `Next: ~/.local/share/blt/loop/install.sh --bin='…'`. Expected as in the report.

### 2-2 (P2) accepted: the checksum failures are tested only with an archive without `loop/`

Reproduced by reading: `tests/cli.rs:19279` removes `staged/loop` and packs again; `tests/cli.rs:19305-19306` writes `SHA256SUMS` for that archive; the failure loop `tests/cli.rs:19308-19332` comes after and packs nothing again. Point 6 asks that the checksum failures "install no skill", which needs an archive with `loop/`. Expected as in the report.

### 2-3 (P3) accepted: no test for "replaces an older copy" and for the `Next:` line without `--dir`

Reproduced: mutant M8 (`install.sh:134` `rm -rf "$share/loop"` replaced with `:`), in a copy of the worktree with its own `CARGO_TARGET_DIR`: `cargo test --test cli release_scripts_trust_only_published_checksums` passes. Two runs of that `install.sh` with the same `HOME` leave `~/.local/share/blt/loop/.loop.4018260`: the new copy goes inside the old one, and the old skill is installed again. Expected as in the report.

## Verified claims

Gates, run by me in the worktree: `cargo fmt --check` exit 0; `cargo clippy --all-targets -q -- -D warnings` exit 0; `cargo test -q`: 215 passed, 0 failed (one run).

Probes (local release made as the workflow makes it: `cp -R licenses loop`, `tar -czf`, `sha256sum`; temporary `HOME`; no `CLAUDE_CONFIG_DIR`):

- Point 2, `curl | sh` form: `cat install.sh | bash -s -- --version 9.9.9` and the same with `dash`: exit 0; order `installed blt`, two completion lines, `add … to PATH to run blt`, then the skill output, last line the `(Devin)` line. The child `loop/install.sh` does not read stdin (`grep` of `loop/install.sh`: no `read`, `jq` only in the tool check), so the piped script is not cut.
- Point 2, `DIR` first on `PATH` in the product code: `install.sh:136` read (`PATH="$dir:$PATH" "$share/loop/install.sh" "--bin=$dir"`); the probe runs above print no `so that blt-loop runs as a command` line.
- Point 1: workflow diff read (`cp -R licenses loop "dist/$name/"`, `Copy-Item loop … -Recurse`); `SHA256SUMS` step not changed. See lead-1 for the Windows line ends.
- Point 3: `formula.sh` diff read: `pkgshare.install "loop"`, `caveats` with the two lines of the contract, `assert_predicate pkgshare/"loop/install.sh", :executable?`. The formula `url` is the `.tar.gz` archive (`formula.sh:23`), which is made on Unix, so LF.
- Point 4: `install.ps1` diff read: `-NoLoop`; old archive prints the "has no blt-loop" line and writes no `loop`; the copy is staged then moved; `\` to `/` before `'` to `'\''`; the two lines after `installed blt …`. Not run by me (report 2 ran it with `pwsh`).
- Point 5: diff of `README.md`, `loop/README.md`, `site/index.html` read. `grep -rn "optional-blt-loop|(#blt-loop)|#install)"` (without `target`, `.git`, `.blt`): links only to `#blt-loop` (`README.md:28`, `:59`, `:261`) and `#install` (`README.md:668`); headings `## Install` (`:24`) and `### blt-loop` (`:663`) exist, and no other heading makes `#blt-loop`. The `.zip` sentence names `loop/` (`README.md:134-135`). Windows text has `jq`, the `refusing to replace` fix and WSL in both files. Text is Basic English.
- Point 6: test diff read; gaps in 2-1, 2-2, 2-3.
- Point 7: `git status --short` shows no change in `loop/install.sh`, `loop/bin/loop`, `src/`.

Mutants:

- M6 (skill run without `DIR` on `PATH`), as a probe with the test's assertions: survives on this machine (2-1).
- M8 (older copy not removed), run with `cargo test`: survived (2-3).
- Other points of 2 (order, `exit 0` on failure, quoting, old archive, `--no-loop`, `Next:` line): report 2 ran mutants M1-M5, M7, M10, all killed; I did not run them again.
- No mutants for points 1, 3, 4, 5: workflow, formula text, PowerShell and documents, checked by reading and probes.

## Not verified

- That the `windows-latest` runner has `core.autocrlf=true` (lead-1): not run on GitHub. To confirm: a release trial run, then `unzip -p blt-…-x86_64-pc-windows-msvc.zip '*/loop/install.sh' | file -`.
- Git Bash on Windows (`sh 'C:/…'`, `ln -s`), Homebrew (`pkgshare.install` modes, `brew audit`): no Windows machine, no `brew`.
- `loop_session_does_not_start_a_gone_role_again` flake of report 2: passed in my one full run.
