# Handoff: B69, round 02

## Summary

Round 02 adds the tests from the round-01 decision: D1 (tag only on `origin`), D2 (`main` behind `origin/main`) and D3 (trial run check for `main` in `release.yml`). Only `tests/cli.rs` changed in this round; `packaging/release.sh` and `release.yml` are as in round 01. Nothing is committed. The developer did not run steps 3 to 6 of the script.

## Changes

- `tests/cli.rs`, `release_workflow_trial_run_publishes_nothing`: asserts that the step "Check that a trial run is on main" comes before the release job, has `if: github.ref_type != 'tag'`, runs `[ "$GITHUB_REF" = refs/heads/main ] || {` and `exit 1` (D3).
- `tests/cli.rs`, `release_script_refuses_before_network`:
  - `origin` is now a bare repository on a local path (`origin.git` in the test directory), with `main` pushed to it; it was `https://example.invalid/billet.git`.
  - Two `gh` stubs: `gh-out` (every call exits 1, as before) and `gh-in` (only `gh auth status` exits 0). Both write each call to the call log.
  - New case D1: tag `vVERSION` pushed to `origin` and deleted here; the script with `gh-in` stops with `release: tag vVERSION exists on origin`, exit 1, calls only `gh auth status`.
  - New case D2: a commit pushed to `origin` `main` (one commit ahead of local `main`); the script with `gh-in` stops with `release: main is behind origin/main`, exit 1, calls only `gh auth status`.
  - The local tag case now asserts the full message `release: tag vVERSION exists` with its line end, so it does not match the `exists on origin` message.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Version 1.4.0 in `Cargo.toml`, `Cargo.lock`, README install line | `sh packaging/check-release.sh 1.4.0 v1.4.0` → `release check: 1.4.0`, exit 0 (round 02 run) |
| `packaging/notes/v1.4.0.md` says the `recall --json` change | unchanged since round 01; tests/cli.rs:17743-17746 asserts the file for the package version exists |
| `release.yml` gives the notes file to `gh release create --notes-file`, before generated notes | tests/cli.rs:17740-17741 (unchanged assertions); bash probe in round 01 |
| Trial run by `workflow_dispatch`, test and build only, publishes nothing | tests/cli.rs:17720-17728. Not run on GitHub (not verified there) |
| D3: trial run check for `main` | tests/cli.rs:17729-17739. Mutant M11 (`[ "$GITHUB_REF" = refs/heads/main ] ||` → `true ||` in `release.yml`): test panics at tests/cli.rs:17735, FAILED; file restored (`cmp` with the copy: same) |
| A run from a tag works as now | unchanged since round 01. Not run on GitHub (not verified there) |
| Script refuses, with no network: not on `main` | tests/cli.rs:17872, no stub calls |
| … `gh` missing | tests/cli.rs:17868 (`PATH` without `gh`), no stub calls |
| … `gh` not logged in | tests/cli.rs:17869, the only call is `gh auth status` |
| … tree has changes | tests/cli.rs:17876 (new file), :17879 (changed file), no stub calls |
| … version does not match | tests/cli.rs:17882 (`9.9.9`), no stub calls |
| … tag exists here | tests/cli.rs:17906-17907, message `release: tag vVERSION exists` + line end, no stub calls |
| D1: … tag exists only on `origin` | tests/cli.rs:17884-17892: tag pushed to the local bare `origin`, deleted here; exit 1, message `release: tag v1.4.0 exists on origin`, calls only `gh auth status` (assertions in `refuses`, tests/cli.rs:17849-17855). No network: `origin` is a local path. Mutant M12 (`git ls-remote` condition → `false` at `packaging/release.sh:67`): test panics at tests/cli.rs:17853, FAILED; file restored |
| D2: … `main` behind `origin/main` | tests/cli.rs:17894-17904: `origin` `main` one commit ahead; exit 1, message `release: main is behind origin/main`, calls only `gh auth status`. Mutant M13 (`true ||` before the behind check at `packaging/release.sh:66`): test panics at tests/cli.rs:17853, FAILED; file restored |
| No network in the test | `origin` is a bare repository on a local path, `GIT_ALLOW_PROTOCOL=file`, `PATH` has only symlinks to `sh git tr sed head awk grep` and stubs |
| Script steps 2 to 7 | not verified by a run: steps 3 to 6 are for the person |
| README describes the script and the failed tag run | unchanged since round 01: README.md:472 (Releases), :499 (script), :520-526 (tag run fails) |
| Gates | see Checks run |

## Contract notes

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: no output, exit 0.
- `cargo test --locked`: 11 + 200 passed, 0 failed, exit 0.
- `sh packaging/check-release.sh 1.4.0 v1.4.0`: `release check: 1.4.0`, exit 0.
- `cargo package --locked --allow-dirty`: exit 0 (`--allow-dirty` only because nothing is committed).
- Mutants M11, M12, M13: each made its test fail (see Evidence); after each, the file was restored from a copy and `cmp` showed no difference.

## Disputed

None. The round-01 disputed points were decided in `.blt/docs/5b3a08/review/round-01/decision.md` (Rejected points); no change for them.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b69
Branch: b69-release-1-4-0
Fingerprint: HEAD d48d1aa86f9433a816a3f3240d6ea5dcdb0b8b44 diff f62dc83d72b9 untracked 03a6c4651705
