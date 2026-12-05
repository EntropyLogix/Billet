# Audit: B94, round 01 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B94 --extra 2`: `Code: matches the handoff (HEAD bc729b03a4a409be97423758af03f4d63828e441 diff 23dc02201d1f untracked e69de29bb2d1)`. Audited in `/config/workspace/Billet-b94`. `git status --short`: only the 8 files of the handoff are changed; `git diff --stat bc729b0 -- loop/install.sh loop/bin/loop src` is empty.

## Findings

### 2-1 (P2) The test does not prove that the skill run has `DIR` first on `PATH`

- Where: `install.sh:136`; `tests/cli.rs:19133-19143` (the `install` closure passes the `PATH` of the test process).
- Problem: point 2 says `loop/install.sh` runs "with `DIR` (...) first on `PATH`". The test passes also when `install.sh` does not put `DIR` on `PATH`, because the host has another `blt` on `PATH` (`which -a blt`: `/config/.local/bin/blt`, `/config/.cargo/bin/blt`). So the test result depends on the machine. On a machine with no `blt`, this mistake breaks every default install (the skill run fails), and with a `blt` it adds a second PATH hint (`add DIR to PATH so that blt-loop runs as a command`) into the skill output, against the order of point 2 and D2.
- Reproduce: in a copy of the worktree, remove `PATH="$dir:$PATH" ` from `install.sh:136`; `cargo test --test cli release_scripts_trust_only_published_checksums` passes (mutant M6 survived). Then run that `install.sh` with a local release and a `PATH` with no `blt`: output `blt-loop needs on PATH: blt` and `Next: ~/.local/share/blt/loop/install.sh --bin='…'`. With the host `PATH`, the output has the line `add …/bin1 to PATH so that blt-loop runs as a command` before the last line.
- Expected: the test fails on any machine when the skill run does not have `DIR` first on `PATH`: for example the default run has a `PATH` with no other `blt`, or the test checks that no `so that blt-loop runs as a command` line is printed.

### 2-2 (P2) The checksum failures are tested only with an archive without `loop/`

- Where: `tests/cli.rs:19279-19280` (the archive is packed again without `loop/`), `tests/cli.rs:19305-19306` (new `SHA256SUMS` for that archive), `tests/cli.rs:19308-19332` (the checksum failures).
- Problem: point 6 asks that "the existing checksum failures still install nothing, and install no skill". The three failure runs use the archive without `loop/`, so "install no skill" cannot fail there: that archive has no skill to install. The required case (an archive with `loop/`) is not tested.
- Reproduce: read the lines above: `fs::remove_dir_all(staged.join("loop"))` and `pack()` come before `let tampered = …` and the failure loop; nothing packs `loop/` again.
- Expected: the checksum failure runs use an archive that has `loop/`, and they still check exit 1, no `DIR` and no `HOME` (so no skill and no `~/.local/share/blt`).

### 2-3 (P3) Two `install.sh` branches have no test: the copy replaces an older one, and the `Next:` line without `--dir`

- Where: `install.sh:134` (`rm -rf "$share/loop"`), `install.sh:138` (`dir_given`); `tests/cli.rs` (every run removes `HOME` first and gives `--dir`).
- Problem: point 2 says the copy "replaces an older copy", and that ` --bin='DIR'` is added only when `--dir` was given. No test covers either. Mutant M8 (drop `install.sh:134`: the new copy goes to `~/.local/share/blt/loop/.loop.PID`, and the old skill is installed again after an upgrade) and mutant M9 (`--bin=` always added) both survived. A probe shows that the code is right now (see "Verified claims").
- Reproduce: in a copy of the worktree, replace `install.sh:134` with `:`, or `if [ "$dir_given" = yes ]` with `if true`; `cargo test --test cli release_scripts_trust_only_published_checksums` passes.
- Expected: a test runs `install.sh` twice with the same `HOME` and checks that a file put in the old copy is gone; a test of a failed skill install without `--dir` checks that the last line is `Next: ~/.local/share/blt/loop/install.sh`.

## Verified claims

Gates (run by me in the worktree): `cargo fmt --check` exit 0; `cargo clippy --all-targets -q -- -D warnings` exit 0; `cargo test -q`: run 1 and run 2 failed 1 test (`loop_session_does_not_start_a_gone_role_again`, see "Not verified"), run 3: 215 passed, 0 failed.

Probes, with a local release made as the workflow makes it (`cp -R licenses loop`, `tar -czf`, `sha256sum`), temporary `HOME`, no `CLAUDE_CONFIG_DIR`:

- Point 1: `tar -tvzf`: `loop/install.sh` and `loop/bin/loop` are `-rwxr-xr-x`; `git ls-files -s`: both `100755`. `SHA256SUMS` is one line per archive (workflow step not changed). Workflow read: `cp -R licenses loop "dist/$name/"` and `Copy-Item loop "dist/$name/loop" -Recurse`. Not run on GitHub.
- Point 2, default run without `--dir`, `~/.local/bin` not on `PATH`: order is `installed blt`, two completion lines, `add … to PATH to run blt`, then the skill output; the last line is the `/agents:blt-loop … (Devin)` line; exit 0; `~/.local/bin/blt-loop` is a link to `~/.claude/skills/blt-loop/bin/loop`.
- Point 2, same result as a clone install: `diff -r` of the four skill directories after `install.sh` and after `loop/install.sh` from the worktree: same; the same link target.
- Point 2, `DIR` on `PATH`: no PATH line at all.
- Point 2, second run with a stale file in `~/.local/share/blt/loop/`: the file is gone, no `.loop.*` left, exit 0.
- Point 2, failure without `--dir` (a `blt-loop` file): last line `Next: ~/.local/share/blt/loop/install.sh`, exit 0. Failure without `jq` and `--dir "…/my 'b' dir"`: `blt` installed, last line `Next: ~/.local/share/blt/loop/install.sh --bin='…/my '\''b'\'' dir'`, exit 0; that line run with `sh -c` installs the link, exit 0.
- Point 2, old archive with an older copy in `~/.local/share/blt/loop/`: last line is the "has no blt-loop" line, exit 0, no file under `~/.local/share/blt` changed. `--no-loop` with an older copy: no change there, no blt-loop or `Next:` line.
- Point 2, relative `--dir rbin`: works; the link is absolute.
- Point 3: `formula.sh` output read: `pkgshare.install "loop"`, the two `caveats` lines as in the contract, `assert_predicate pkgshare/"loop/install.sh", :executable?`. Not run in Homebrew (no `ruby`, no `brew`).
- Point 4: `install.ps1` run with `pwsh` on Linux against a local HTTP server on 127.0.0.1 (a `.zip` made with `Compress-Archive`): default run with `-Dir "…/w 'x' dir"` prints `installed blt …`, `blt-loop needs Git Bash or WSL. To install it, run this in Git Bash:`, `Next: sh '…/w '\''x'\'' dir/loop/install.sh'`, exit 0, and `$Dir/loop` has the files; a second run replaces a stale file; `-NoLoop`: only `blt.exe`, no lines; old `.zip` without `loop`: the "has no blt-loop" line last, exit 0, the older `loop` kept; old `.zip` with `-NoLoop`: no such line. The printed `sh '…'` line runs in `sh -c` and installs the skill. The `\` to `/` change was read, not run (Linux paths have no `\`).
- Point 5: diff read. README: install block says `install.sh` installs `blt` and blt-loop and names `--no-loop`; Homebrew block shows the `sh "$(brew --prefix)/share/blt/loop/install.sh"` step; Windows text gives the `Next:` step in Git Bash, `jq`, the `refusing to replace` fix and WSL; the `.zip` sentence names `loop/`. `grep -rn optional-blt-loop` (repository, without `target`, `.git`, `.blt`): no match; `### blt-loop` is the only heading with that anchor (`grep -n "^#" README.md`). `loop/README.md` Install has the same Windows text. Site: install block and loop-install block changed; `git clone` stays as one more way. Text is Basic English.
- Point 6: test read (`tests/cli.rs:19109-19364`). See 2-1, 2-2, 2-3 for the gaps.
- Point 7: no change in `loop/install.sh`, `loop/bin/loop`, `src/` (command above).

Mutants (in a copy in a temporary directory, each run only `release_scripts_trust_only_published_checksums`, test binary checked to point to the copy):

- M1 PATH line moved after the skill output: killed.
- M2 failure ends with `exit 1`: killed.
- M3 no `'\''` quoting in `--bin=`: killed.
- M4 no check for an old archive: killed.
- M5 `--no-loop` ignored: killed.
- M6 skill run without `DIR` on `PATH`: survived (2-1).
- M7 "has no blt-loop" line printed with `--no-loop`: killed.
- M8 older copy not removed: survived (2-3).
- M9 `--bin=` always added: survived (2-3).
- M10 no `Next:` line on failure: killed.

No mutants: points 1, 3, 4, 5 (workflow, formula text, PowerShell and documents: checked by reading and probes; no test runs the workflow or `install.ps1`, out of scope).

## Not verified

- `loop_session_does_not_start_a_gone_role_again` (`tests/cli.rs:12357`, `kill -KILL -- -PGID` fails) failed in 2 of 3 full runs in the worktree, at load average about 25 (other sessions ran tests). It passed alone and in the third full run (load about 16); the base commit passed once. This diff changes no code or test on that path, so I think it is a timing problem, not a regression. To confirm: run the full suite of the base commit several times under the same load.
- Git Bash on Windows (`sh 'C:/…/install.sh'`, `ln -s`), and `Join-Path` with `\` on Windows: no Windows machine.
- Homebrew: the executable bit after `pkgshare.install`, `brew audit` and `brew style` of the formula: no `brew`.
- The release workflow on GitHub runners: not run.
