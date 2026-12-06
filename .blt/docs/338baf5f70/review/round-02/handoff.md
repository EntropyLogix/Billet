# Handoff: B111, round 02

## Summary

blt-loop warns if its version is older than blt or is unknown. The warning
does not stop the command when `HOME` is unset or empty. It gives a
command that can run the source installer.

## Changes

- `loop/bin/loop`: use the full installer path without `HOME`. Use `sh`
  when the source installer is not executable.
- `tests/cli.rs`: check the command on `PATH` without `HOME` and run the
  printed command for a source path with a space and an apostrophe.
- `README.md` and `packaging/notes/v1.4.5.md`: tell people to install the
  skill again once so it can warn.
- The round 01 changes still put `VERSION` in release archives and save the
  installed version and source path in each skill copy.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Version from a release | `.github/workflows/release.yml:93,105` writes `loop/VERSION` to both archive types. `tests/cli.rs:19307,19364-19372` checks that the Unix installer saves the archive version in all four copies. Release jobs and native Windows and macOS installs did not run here. |
| Version from a clone | `tests/cli.rs:20190-20197` checks the Cargo package version and source installer path in each copy. |
| Equal and newer skill | `tests/cli.rs:20001-20008` checks empty stderr for both, with the same stdout and exit `0`. |
| Older skill and same command result | `tests/cli.rs:20009-20021,20036-20048` checks one warning on stderr, the same stdout, and the same exit codes (`0` and `2`). It checks that `1.10.0` is newer than `1.9.0`. |
| D1: `HOME` unset or empty | `tests/cli.rs:19969-20000,20022-20034` runs the installed command on `PATH` in both cases. It checks one warning with the full path on stderr, the same stdout, and exit `0`. |
| D2: source exists but is not executable | `tests/cli.rs:20050-20087` installs a mode `0644` source with `sh`, then runs the printed `sh` command as is. The path has a space and an apostrophe. The new `VERSION` is installed and the warning stops. |
| Source is gone | `tests/cli.rs:20089-20094` removes the installer and checks that stderr gives the README install link. |
| Missing `VERSION` | `tests/cli.rs:20095-20104` removes the active copy's file and checks `unknown` on stderr, the same stdout, and exit `0`. |
| D3: one reinstall | `README.md:692-694` and `packaging/notes/v1.4.5.md:16-17` both state that an old copy cannot warn and must be installed again once. |
| Pre-release and build versions | `tests/cli.rs:20106-20115` checks that build text does not affect order, `rc.10` is newer than `rc.9`, and a release is newer than its pre-release. |
| Homebrew caveats and PowerShell `Next:` | The diff leaves `packaging/homebrew/formula.sh` and `install.ps1` unchanged. |

## Contract notes

The person chose a one-time reinstall for old copies. D3 documents it in
both places, and the missing `VERSION` test uses the new launcher.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: each
  passed 13 library tests and 253 CLI tests.
- `sh -n loop/bin/loop`, `sh -n loop/install.sh`, and `git diff --check`:
  passed. `git status --short` showed only the six issue files.
- The tests used a new temporary directory outside the project registry and
  removed it at the end. `blt init` does not allow a registry inside another.

## Disputed

None. Round 01 rejected the request to make an old installed copy warn
without a reinstall. The old launcher has no version check.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b111
Branch: b111-warn-when-the-blt-loop-skill-is-older-than-blt
Fingerprint: HEAD ae680d88c1cbd57129d26482a00d19b34b280cf8 diff 5178ba8da5f6 untracked e69de29bb2d1
Change: 3451ed7529914139272b545c662e49562963bca9
