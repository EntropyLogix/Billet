# Contract audit: B94

## Verdict

changes needed

## Findings

### CA1 (P2) install.ps1 has no rule for an archive without `loop`

- Where: contract, Done when point 4; architecture.md D6.
- Problem: `install.ps1 -Version X.Y.Z` can install an old release, whose
  `.zip` has no `loop` directory. For `install.sh` the contract gives a rule
  (point 2, third bullet, D3: a fixed line, exit 0). Point 4 and D6 give no
  rule for `install.ps1`. The script has `$ErrorActionPreference = 'Stop'`
  (`install.ps1:7`) and places `blt.exe` before the new step, so a plain
  `Copy-Item` of a missing `loop` throws after `blt.exe` is in place: the run
  ends with an error, but `blt` is installed. Other readings (print nothing,
  print the D6 lines for a path that does not exist) are also possible. No
  test runs `install.ps1` (Out of scope), so only the contract can fix the
  behaviour. The person asked that Windows works "like the others, as far as
  possible" (`questions/01-architect.md`, second answer, point 4).
- Reproduce: read `install.ps1:58-69` and point 4; ask what
  `install.ps1 -Version 1.4.3` prints and returns when the zip has no `loop`.
- Expected: point 4 (and D6) says what `install.ps1` does when the archive
  has no `loop`, for example: `blt.exe` is installed, it prints the D3 line
  (`blt X.Y.Z has no blt-loop; install blt-loop from a newer release or from a clone`),
  prints no D6 lines, writes no `$Dir\loop`, and ends without error.

### CA2 (P3) `--no-loop` with an old release: D3 line or not

- Where: Done when point 2, third and fourth bullets.
- Problem: the third bullet says the D3 line is printed when the archive has
  no `loop/install.sh`; the fourth says `--no-loop` works "as now". For
  `--no-loop --version 1.4.3` both apply, and the order is not stated.
- Reproduce: read point 2; run in mind `install.sh --no-loop --version 1.4.3`.
- Expected: one sentence, for example "with `--no-loop` the D3 line is not
  printed".

### CA3 (P3) Place of the "add DIR to PATH" line is not stated

- Where: Done when point 2, first and second bullets; D2 ("`install.sh` adds
  no line after it").
- Problem: `install.sh` now ends with `add $dir to PATH to run blt`
  (`install.sh:110-113`). The contract fixes the `Next:` line as last on
  failure and D2 says no line comes after the `loop/install.sh` output, so
  this line must move before the skill run, but the contract does not say so.
  Also, because `DIR` is first on `PATH` for the run,
  `loop/install.sh` prints no PATH hint of its own (`loop/install.sh`,
  `link_command`, `case ":$PATH:"`), so the `install.sh` line is the only
  hint and must not be lost.
- Reproduce: read `install.sh:105-113` and `loop/install.sh` `link_command`.
- Expected: point 2 says that the PATH line comes after the completion lines
  and before the skill output, and that it stays when `DIR` is not on `PATH`.

### CA4 (P3) README anchor `#optional-blt-loop` breaks

- Where: Done when point 5; `README.md:242` links
  `[blt-loop](#optional-blt-loop)`; the heading is `README.md:644`.
- Problem: point 5 and D7 change the "Optional: blt-loop" heading, but no
  text names the link to it, which then points to nothing.
- Reproduce: `grep -n "optional-blt-loop" README.md`.
- Expected: point 5 says that links to the renamed heading change with it
  (or the README section is named, so the developer updates `README.md:242`).

### CA5 (P3) The `Next:` lines are not quoted for paths with spaces or quotes

- Where: Done when point 2, second bullet (` --bin=DIR`); point 4
  (`Next: sh 'PATH'`).
- Problem: `--dir` may hold a space (`--dir "/opt/my tools"`), and a Windows
  user name may hold `'` (`C:\Users\O'Brien`). Then the printed command does
  not run as printed. The contract gives the line as text with no rule for
  such values.
- Reproduce: read point 2 and point 4; put `DIR=/opt/my tools` or
  `$Dir=C:\Users\O'Brien\AppData\Local\Programs\blt` into the lines.
- Expected: the contract says that the value is quoted for the shell (for
  example `--bin='DIR'`, and `'` in a PowerShell path written as `'\''`), or
  says that such paths are not supported.

### CA6 (P3) Windows: the re-run after an upgrade may refuse

- Where: point 4, D6, architecture "Risks" (MSYS `ln -s`); README text that
  tells Windows users to run the command again after an upgrade.
- Problem: `loop/install.sh` accepts an existing `DIR/blt-loop` only when it
  is a symlink (`ours`: `[ -L "$1" ]`), and `loop/bin/loop` finds its files by
  following symlinks (`resolve`). If Git Bash makes `ln -s` a copy, the
  first run leaves a `blt-loop` copy that cannot find `roles/`, and the
  second run stops with `refusing to replace …: it is not a blt-loop link`.
  The contract now sends every Windows user to this path and tells them to
  run it again; point 7 does not let `loop/install.sh` change. This is the
  same as a clone install in Git Bash today, so it is a note, not a block.
- Reproduce: read `loop/install.sh` (`ours`, `check_link`) and
  `loop/bin/loop:4-18`. Not run on Windows (see Not verified).
- Expected: point 5 says what README tells Windows users about this limit
  (for example: remove `~/.local/bin/blt-loop` before a re-run, or use WSL),
  or the architect states that it is accepted as is.

## Sources

- `blt show B94` (contract), `.blt/docs/0954eb/architecture.md`,
  `.blt/docs/0954eb/questions/01-architect.md`, `AGENTS.md`.
- Code read: `install.sh`, `install.ps1`, `loop/install.sh`,
  `loop/bin/loop` (lines 1-40), `packaging/homebrew/formula.sh`,
  `packaging/check-release.sh`, `.github/workflows/release.yml`,
  `tests/cli.rs` (`release_scripts_trust_only_published_checksums`,
  `loop_install_and_uninstall`, `check_release_metadata`), `README.md`
  (Install, Installation details, Optional: blt-loop), `loop/README.md`
  (Install), `site/index.html` (install blocks), `SPEC.md:104-107`,
  `CONTRIBUTING.md:24`, `Cargo.toml` (`include`).
- Commands: `git ls-files -s loop install.sh install.ps1 packaging`
  (`loop/install.sh` and `loop/bin/loop` are `100755`, so `cp -R` keeps them
  executable, point 1); `grep -rn "optional-blt-loop"` (CA4);
  `command -v jq git` (both present on this machine, needed by the point 6
  tests).
- Checked and found consistent: point 1 against `release.yml` (the checksum
  step stays one line per archive); point 3 against Homebrew `pkgshare` and
  the unquoted `cat <<EOF` in `formula.sh` (`#{HOMEBREW_PREFIX}` has no `$`,
  so the shell keeps it as text); point 2 failure cases against
  `loop/install.sh` (the `jq`/`git` check and `check_link` exit 1 before any
  skill is written); point 6 against the existing local-release test (it has
  `BLT_RELEASES_URL`, temporary `HOME`, `--dir` outside `HOME`); point 7
  (`Cargo.toml` `include` has no `loop/`, so `cargo package` does not change).

## Not verified

- Git Bash behaviour of `ln -s` and of `sh 'C:/…/install.sh'` (CA6): no
  Windows machine here.
- That Homebrew keeps the executable bit of `loop/install.sh` in `pkgshare`
  and that `brew audit` accepts the `caveats` text: Homebrew not run.
- `install.ps1` and the release workflow were read, not run.
