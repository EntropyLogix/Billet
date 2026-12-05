# Handoff: B94, round 02

## Summary

Round 01 changes C1-C4 are done. `loop/` has LF in every clone, the Windows job fails on a CR, and the install test now fails for the three mutants M6, M8 and M9. `loop/install.sh`, `loop/bin/loop` and `src/` are not changed.

## Changes

- `.gitattributes` (new): `loop/** text eol=lf`.
- `.github/workflows/release.yml` (Windows step): after `Copy-Item loop`, a check that stops the job (exit 1) when a file under `dist/$name/loop` has a byte 13.
- `tests/cli.rs`, `release_scripts_trust_only_published_checksums`:
  - `install` runs with a `PATH` of symlinks to the host tools without `blt` (C2).
  - the archive gets `loop/` again before the checksum failures (C3).
  - a second run with the same `HOME` (stale file, no `.loop.*`), and a failed skill install without `--dir` (C4).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| C1 LF in a CRLF clone | `git -c core.autocrlf=true clone` of the worktree, then `.gitattributes` copied in and `rm -rf loop; git checkout -- loop`: `git ls-files --eol loop/install.sh loop/bin/loop` gives `w/lf attr/text eol=lf` for both. Before the file: `w/crlf`. `grep -rlI $'\r' loop` finds nothing. |
| C1 workflow check | `release.yml` read only, not run (workflow is out of scope for tests). The step lists files under `dist/$name/loop` that contain byte 13 and exits 1. Not verified by run. |
| C2 M6 | `install.sh:136` without `PATH="$dir:$PATH" `: test fails (`tests/cli.rs:19170`), with the host `PATH` of this machine, which has `/config/.local/bin/blt` and `/config/.cargo/bin/blt`. Restored file: test passes. |
| C3 checksum failures | `tests/cli.rs`: before `let good` of the failure loop, `loop/` is copied back, the archive is packed again, and `tar -tzf` must list `/loop/install.sh`. The three runs still check exit 1, message, no `DIR`, no `HOME`. |
| C4 M8 | `install.sh:134` replaced with `:`: test fails (`tests/cli.rs:19197`, the stale file). |
| C4 M9 | `if [ "$dir_given" = yes ]` replaced with `if true`: test fails (`tests/cli.rs:19298`, last line of the run without `--dir`). |
| Contract 7 gates | `cargo fmt --check` ok; `cargo clippy -q --all-targets -- -D warnings` ok; `cargo test -q`: 215 passed, 0 failed. |
| Contract 7 scope | `git status --short`: the 8 files of round 01, plus `.gitattributes`; `loop/`, `src/` not changed. |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --check`, `cargo clippy -q --all-targets -- -D warnings`, `cargo test -q` (215 passed).
- Mutants M6, M8, M9 each run once, each makes the test fail; `install.sh` restored and compared with a copy (no difference).

## Disputed

None.

## Unrelated problems recorded

None. Note: `rm -rf` of my scratch clone `tmp/crlf` was refused by the sandbox; the directory is left in the ignored `tmp/` of the main checkout.

Worktree: /config/workspace/Billet-b94
Branch: b94-install-blt-loop-with-the-blt-installers
Fingerprint: HEAD bc729b03a4a409be97423758af03f4d63828e441 diff 066cf8504266 untracked 9ef705f60440
Change: 7a8856b1255033ade0f5410df41b696c5e59d794
