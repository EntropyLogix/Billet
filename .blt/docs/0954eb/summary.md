# Archive: B94

## Work

blt-loop is now a part of Billet's install, not an extra.
- Release archives (all six) have a `loop/` copy; `.tar.gz` keeps `install.sh` and `bin/loop` executable. `.gitattributes` gives `loop/**` LF line ends, and the Windows job fails on a CR.
- `install.sh` installs blt-loop by default: it puts `loop/` in `~/.local/share/blt/loop/`, runs its `install.sh --bin=DIR`, and links `DIR/blt-loop`. If that fails, `blt` stays, the last line is a `Next:` line, exit 0. An old archive without `loop/` gets a "has no blt-loop" line. `--no-loop` turns it off.
- Homebrew formula installs `loop` into `pkgshare` and prints a `Next:` caveat.
- `install.ps1` puts `loop` in `$Dir\loop` and prints a `Next: sh '...'` line for Git Bash; `-NoLoop` turns it off.
- README, `loop/README.md` and the site show blt-loop as a part of Billet, with the Git Bash limit.
- Tests in `tests/cli.rs` cover the default run, PATH order, `--no-loop`, failed skill install, old archive, checksum failures and the formula.

## Decisions

- Install blt-loop by default, with the same result as a manual clone install: it is the strength of the project and should not be hidden.
- A missing `jq` or `git` keeps `blt` installed and exits 0.
- Homebrew only puts the files and prints the next step, because a formula cannot write to `~/.claude`.
- Windows works like Homebrew: it prints what to do next.
- Fixing the site is part of this issue.

## Rejected points

None.

## Commits

485c339 Install blt-loop with the blt installers
2a6793c Close Install blt-loop with the blt installers (closing commit)

## Full documents

Full documents commit: 2a6793c043a26b045ac62ad968255ba0e7bcb723
git show '2a6793c043a26b045ac62ad968255ba0e7bcb723:.blt/docs/0954eb/architecture.md'
git show '2a6793c043a26b045ac62ad968255ba0e7bcb723:.blt/docs/0954eb/contract-audit-prev.md'
git show '2a6793c043a26b045ac62ad968255ba0e7bcb723:.blt/docs/0954eb/contract-audit.md'
git show '2a6793c043a26b045ac62ad968255ba0e7bcb723:.blt/docs/0954eb/questions/01-architect.md'
git show '2a6793c043a26b045ac62ad968255ba0e7bcb723:.blt/docs/0954eb/review/round-01/audit-2.md'
git show '2a6793c043a26b045ac62ad968255ba0e7bcb723:.blt/docs/0954eb/review/round-01/audit-lead.md'
git show '2a6793c043a26b045ac62ad968255ba0e7bcb723:.blt/docs/0954eb/review/round-01/decision.md'
git show '2a6793c043a26b045ac62ad968255ba0e7bcb723:.blt/docs/0954eb/review/round-01/handoff.md'
git show '2a6793c043a26b045ac62ad968255ba0e7bcb723:.blt/docs/0954eb/review/round-02/audit-2.md'
git show '2a6793c043a26b045ac62ad968255ba0e7bcb723:.blt/docs/0954eb/review/round-02/audit-lead.md'
git show '2a6793c043a26b045ac62ad968255ba0e7bcb723:.blt/docs/0954eb/review/round-02/decision.md'
git show '2a6793c043a26b045ac62ad968255ba0e7bcb723:.blt/docs/0954eb/review/round-02/handoff.md'
git show '2a6793c043a26b045ac62ad968255ba0e7bcb723:.blt/docs/0954eb/sessions.jsonl'
