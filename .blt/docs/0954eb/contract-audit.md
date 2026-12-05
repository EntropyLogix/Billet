# Contract audit: B94

## Verdict

no findings

## Findings

None. Each finding of the last audit is fixed:

- CA1 (P2) fixed: point 4 now has the rule for an archive without `loop`
  (`blt.exe` installed, the "has no blt-loop" line last, no D6 lines, no
  `$Dir\loop`, no error); D6 says the same. `-NoLoop` prints "none of these
  lines", so it also covers the old-archive line.
- CA2 (P3) fixed: point 2, fifth bullet: with `--no-loop` neither the
  `Next:` line nor the "has no blt-loop" line is printed; D2 and D3 agree.
  Point 6 tests it.
- CA3 (P3) fixed: point 2, first bullet puts `add DIR to PATH to run blt`
  after the completion lines and before the skill output; D2 gives the
  reason (`loop/install.sh` prints no PATH hint, because `DIR` is first on
  `PATH`: `loop/install.sh:108-111`). Point 6 tests it.
- CA4 (P3) fixed: point 5 names the link (`README.md:242`,
  `#optional-blt-loop`) and asks that no link point to a missing heading.
- CA5 (P3) fixed: point 2 quotes `--bin='DIR'` and point 4 quotes
  `sh 'PATH'`, both with `'` written as `'\''`. Point 6 tests the
  `--bin='DIR'` line.
- CA6 (P3) fixed: D7 accepts the Git Bash limit as is, and point 5 says what
  README and `loop/README.md` tell Windows users (Git Bash needs `jq`;
  remove `~/.local/bin/blt-loop` after the `refusing to replace` message;
  WSL has no such limit). `~/.local/bin` is the default `BIN_DIR` of
  `loop/install.sh` (`loop/install.sh:9`), and the Windows `Next:` line
  gives no `--bin`, so the path in the README text is the right one.

Changed text checked, no new problem found: point 2 (order of output,
failure case, old release, `--no-loop`), point 4, point 5, point 6 (new
bullets), D2, D3, D4, D6, D7, D8.

## Sources

- `blt show B94` (contract), `.blt/docs/0954eb/architecture.md`,
  `.blt/docs/0954eb/contract-audit-prev.md`,
  `.blt/docs/0954eb/questions/01-architect.md`, `AGENTS.md`.
- Code read: `install.sh` (whole), `install.ps1` (whole), `loop/install.sh`
  (whole: `BIN_DIR`, `check_link`, `ours`, `link_command`, the `blt jq git`
  check), `packaging/homebrew/formula.sh`, `tests/cli.rs`
  (`release_scripts_trust_only_published_checksums`: `HOME` is a temporary
  directory, `--dir` is a temporary directory, `PATH` comes from the test
  process, so "`DIR` not on `PATH`" is the normal case of the test).
- Commands: `grep -rn "optional-blt-loop\|#install" README.md loop/README.md
  site/index.html CONTRIBUTING.md SPEC.md` (only `README.md:242` links the
  heading at `README.md:644`; `site/index.html:32` links its own
  `#install`); `grep -n "^#" README.md` (headings `## Install`,
  `### Installation details`, `### Optional: blt-loop`).

## Not verified

- Git Bash behaviour of `ln -s` and of `sh 'C:/…/install.sh'`: no Windows
  machine here.
- Homebrew (executable bit in `pkgshare`, `brew audit` of `caveats`): not
  run.
- `install.ps1` and the release workflow: read, not run.
