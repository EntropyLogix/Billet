# Architecture: B94

## Goal

blt-loop is a part of Billet, not a hidden extra. `install.sh` installs it
by default, with the same result as a manual install from a clone.
Homebrew and Windows cannot run the skill installer by themselves, so they
put the skill files in place and print the one command that installs it,
as a `Next:` line. No installer asks questions. README, `loop/README.md`
and the site show this.

## Decisions

Decisions of the person are in `questions/01-architect.md`. Answers to the
contract audit (CA1–CA6) are in D3, D4, D6, D7 and D8.

- D1. Every release archive (four `.tar.gz`, two `.zip`) has a `loop/`
  directory next to `blt`: a copy of the repository's `loop/` directory at
  the tag (`install.sh`, `SKILL.md`, `README.md`, `bin/loop`, `roles/*.md`,
  `templates/*.md`, `agents/openai.yaml`). In `.tar.gz`, `install.sh` and
  `bin/loop` stay executable. `SHA256SUMS` stays one line per archive; the
  archive checksum covers `loop/`. Reason: `loop/` has only the files that
  `loop/install.sh` reads, so a whole copy cannot miss a file.
- D2. `install.sh` installs the skill by default. The order of output:
  1. `installed blt …` and the two completion lines (as now);
  2. `add DIR to PATH to run blt`, when `DIR` is not on the person's
     `PATH` (as now; checked against the `PATH` before the run). It moves
     before the skill output (CA3). It is the only PATH hint: the skill
     run has `DIR` first on `PATH` (`loop/install.sh` needs `blt` on
     `PATH`), so `loop/install.sh` prints no PATH hint of its own;
  3. the output of the skill run, passed through.

  The skill run: put the archive's `loop/` in `~/.local/share/blt/loop/`
  (it replaces an older copy there; staged and moved, so a failed copy
  leaves no half tree) and run `~/.local/share/blt/loop/install.sh
  --bin=DIR` with `DIR` first on `PATH`. `DIR` is the `--dir` value
  (default `~/.local/bin`). The result is the same as `loop/install.sh`
  from a clone: the skill for all agents, the `blt-loop` link next to
  `blt`, and a source copy that can run `--uninstall` or `--claude` later.
  On success `install.sh` adds no line after the skill output.
  `--no-loop` turns this off: nothing is written under
  `~/.local/share/blt/`, no skill or link is installed, and no D3 or D4
  line is printed (CA2).
- D3. If the archive has no `loop/install.sh` (an old release with
  `--version`), and `--no-loop` is not given, `install.sh` installs `blt`
  and the completion files, prints
  `blt X.Y.Z has no blt-loop; install blt-loop from a newer release or from a clone`
  as the last line, writes nothing under `~/.local/share/blt/` (an older
  copy there stays as it is), and exits 0.
- D4. If `loop/install.sh` fails (for example no `jq` or `git`, or a
  `blt-loop` file in `DIR` that is not a blt-loop link), `blt` stays
  installed, the output of `loop/install.sh` says what is wrong, the copy
  in `~/.local/share/blt/loop/` stays, the last line is
  `Next: ~/.local/share/blt/loop/install.sh`, and `install.sh` exits 0.
  When `--dir` was given, the line ends with ` --bin='DIR'`: `DIR` in
  single quotes, each `'` in it written as `'\''`, so the line runs as
  printed when `DIR` has spaces or quotes (CA5). `~` stays as text; the
  shell expands it.
- D5. Homebrew: a formula cannot write to `~/.claude` or `~/.agents`. The
  formula runs `pkgshare.install "loop"` in `install`. `caveats` is
  two lines:

  ```
  To install the blt-loop skill for your agents, run this; run it again after brew upgrade blt.
  Next: #{HOMEBREW_PREFIX}/share/blt/loop/install.sh
  ```

  The formula `test` checks that `pkgshare/"loop/install.sh"` is
  executable.
- D6. Windows: PowerShell cannot run the skill (POSIX shell), so
  `install.ps1` works as Homebrew does. By default it puts the archive's
  `loop` in `$Dir\loop` (it replaces an older copy) and, after the
  `installed blt …` line, prints:

  ```
  blt-loop needs Git Bash or WSL. To install it, run this in Git Bash:
  Next: sh 'C:/…/loop/install.sh'
  ```

  The path is the real `$Dir\loop\install.sh` with `/` in place of `\`,
  in single quotes, each `'` in it written as `'\''` (CA5).
  `-NoLoop` turns this off (no `loop` directory, no lines).
  If the archive has no `loop` (an old release with `-Version`), and
  `-NoLoop` is not given, `blt.exe` is installed, the last line is the D3
  line, no D6 line is printed, `$Dir\loop` is not written (an older copy
  stays), and the script ends without an error (CA1). In WSL the person
  uses `install.sh` (Linux), so WSL works as Linux.
- D7. Git Bash limit (CA6), accepted as is: Git Bash may make `ln -s` a
  copy, and then the `blt-loop` command cannot find its files, and a
  second run of `loop/install.sh` stops with `refusing to replace …: it is
  not a blt-loop link`. This is the same as a clone install in Git Bash
  today; `loop/install.sh` does not change in this issue. README and
  `loop/README.md` say it for Windows: Git Bash needs `jq`; if a run stops
  with that message, remove `~/.local/bin/blt-loop` and run it again; WSL
  has no such limit.
- D8. README and site show blt-loop as a part of Billet: the main install
  block says that `install.sh` installs `blt` and blt-loop (and
  `--no-loop`), and shows the Homebrew and Windows `Next:` step; the
  "Optional: blt-loop" heading and the site's `git clone` block change to
  the new forms; `git clone` and `loop/install.sh` stay as one more way.
  Every link to a renamed heading changes with it (now
  `README.md:242` links `#optional-blt-loop`) (CA4). The site changes in
  this issue.

## Approach

1. Release workflow: the Unix step copies `loop` into `dist/$name/`
   (`cp -R loop`); the Windows step copies it with `Copy-Item -Recurse`.
2. `install.sh`: parse `--no-loop`; move the PATH line before the skill
   step; place the copy and run it (D2, D4), or print the D3 line. Add the
   flag to `usage`.
3. `install.ps1`: `-NoLoop`; copy `loop` and print the D6 lines, or the D3
   line for an archive without `loop`.
4. `packaging/homebrew/formula.sh`: `pkgshare.install "loop"`, `caveats`,
   the check in `test` (D5).
5. Documents (D7, D8): README (Install, Installation details, the blt-loop
   section and the links to it, the "archive contains" sentences),
   `loop/README.md` (Install), `site/index.html` (install block and
   loop-install block).
6. Tests in `tests/cli.rs` with the local release of
   `release_scripts_trust_only_published_checksums` (`BLT_RELEASES_URL`,
   `file://`); the staged archive also has a copy of `loop/`.

## Affected code

- `.github/workflows/release.yml`: the two package steps.
- `install.sh`: flag, copy, run of `loop/install.sh`, messages, usage.
- `install.ps1`: parameter, copy, output lines.
- `packaging/homebrew/formula.sh`: `install`, `caveats`, `test`.
- `tests/cli.rs`: installer and formula tests.
- `README.md`, `loop/README.md`, `site/index.html`.
- Not changed: `loop/install.sh`, `loop/bin/loop`, `src/`.

## Steps

One step; the work is small.

## Risks and open questions

- Tests run `loop/install.sh` for real: `HOME` must be a temporary
  directory, and `CLAUDE_CONFIG_DIR` must be removed from the environment
  (`loop/install.sh` follows it, and it is set on some machines). The test
  needs `jq` and `git` on `PATH`; the README already asks for them, and
  the release workflow installs `jq` on Linux.
- The check "the installer writes only the two completion files under
  HOME" stays, with `--no-loop`.
- `install.sh` now writes to `~/.claude`, `~/.agents`, `~/.gemini` and
  `~/.local/share/blt` by default. Usage and README name `--no-loop`.
- No test runs `install.ps1` or the workflow (no Windows installer test
  exists now). The auditor checks them by reading. Git Bash behaviour
  (D7) is not tested here.
- Homebrew and Windows: the skill copies do not follow an upgrade; the
  caveat says to run the command again, and README says the same for
  Windows.
