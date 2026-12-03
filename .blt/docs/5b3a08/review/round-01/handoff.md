# Handoff: B69, round 01

## Summary

Billet is ready for 1.4.0: the version is 1.4.0, `packaging/notes/v1.4.0.md` exists, `release.yml` takes the notes file and has a trial run by hand on `main` that publishes nothing, and `packaging/release.sh VERSION` does the release steps for the person. README.md, Releases, describes the script. Nothing is committed. The developer did not run steps 3 to 6 of the script.

## Changes

- `Cargo.toml`, `Cargo.lock`, `README.md` (source install line): 1.3.1 → 1.4.0, as in commit 8f9a003 (Release 1.3.1).
- `packaging/notes/v1.4.0.md`: new. `blt recall --json` without a topic now gives an array of `{"topic", "value"}` objects; before 1.4.0 an array of topic names (checked in `git show v1.3.1:src/commands.rs`, `cmd_recall`).
- `.github/workflows/release.yml`:
  - `workflow_dispatch` trigger.
  - test job: new step "Check that a trial run is on main" (`if: github.ref_type != 'tag'`, fails when `GITHUB_REF` is not `refs/heads/main`); the tag check and `check-release.sh VERSION TAG` steps run only for a tag; a trial run runs `check-release.sh` with the version from `Cargo.toml`.
  - build job: new step `id: version` reads the version from `Cargo.toml`; the archive names use it, not `GITHUB_REF_NAME`.
  - release job: `if: github.ref_type == 'tag'`, so a trial run has no `gh release create` and no Homebrew update. `gh release create` gets `--notes-file packaging/notes/$GITHUB_REF_NAME.md` when that file exists, before `--generate-notes` (gh puts the given notes before the generated notes).
- `packaging/release.sh` (new, mode 755): steps 1 to 7 of the contract, `set -eu`, every check ends with `release: ...` and exit 1; usage error exit 2. Order of step 1: local checks first (tools, `main`, clean tree, `check-release.sh VERSION vVERSION`, local tag), then `gh auth status`, `git fetch origin main` and the behind check, then `git ls-remote` for the tag on `origin`. Steps 3 and 6 ask `[y/N]`. Runs are found with `gh run list --workflow W --event E --commit SHA` (waits up to 5 minutes for the run to show), then `gh run watch ID --exit-status`; for the trial run and the tag run an earlier run of the same commit is skipped. Step 5: `blt release VERSION`, `git add .blt`, commit "Seal release VERSION" only when something changed (as commit 2587688), annotated tag `vVERSION` with message "Billet vVERSION" (as v1.3.1). Step 6: `git push --atomic origin main refs/tags/vVERSION`. Step 7: `Next: blt-loop archive <IDs from blt list --release VERSION>`.
- `README.md`, Releases: the checklist is replaced with the script, its 7 steps, what to do when the tag run fails, and the notes file.
- `tests/cli.rs`: new tests `release_workflow_trial_run_publishes_nothing` and `release_script_refuses_before_network`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Version 1.4.0 in `Cargo.toml`, `Cargo.lock`, README install line | `sh packaging/check-release.sh 1.4.0 v1.4.0` → `release check: 1.4.0`, exit 0; existing tests `release_metadata_matches_package_version_and_tag_check`, `release_metadata_check_matches_package_lock_readme_and_tag` pass |
| `packaging/notes/v1.4.0.md` says the `recall --json` change | file read; tests/cli.rs:17732 asserts the file for the package version exists |
| `release.yml` gives the notes file to `gh release create --notes-file`, before generated notes | tests/cli.rs:17729-17730; bash probe of the step script in a temp dir: with `packaging/notes/v1.4.0.md` → `gh release create v1.4.0 --notes-file packaging/notes/v1.4.0.md --generate-notes`; without the file → `gh release create v9.9.9 --generate-notes` |
| Trial run by `workflow_dispatch`, test and build only, publishes nothing | tests/cli.rs:17720 (`workflow_dispatch:` trigger), :17723 (release job `if: github.ref_type == 'tag'`), :17724-17728 (no `gh release` or `TAP_TOKEN` before the release job); YAML parse with python `yaml.safe_load`: triggers `['push', 'workflow_dispatch']`. Not run on GitHub (not verified there) |
| A run from a tag works as now | tag steps unchanged except `if: github.ref_type == 'tag'`; existing tag check test passes. Not run on GitHub (not verified there) |
| Script refuses, with no network: not on `main` | tests/cli.rs:17843, no call to the `gh`, `cargo`, `blt` stubs |
| … `gh` missing | tests/cli.rs:17839 (`PATH` without `gh`), no stub calls |
| … `gh` not logged in | tests/cli.rs:17840, the only call is `gh auth status` |
| … tree has changes | tests/cli.rs:17847 (new file), :17850 (changed file), no stub calls |
| … version does not match | tests/cli.rs:17853 (`9.9.9`), no stub calls |
| … tag exists | tests/cli.rs:17856 (local tag), no stub calls. The check of the tag on `origin` needs the network; not tested |
| No network in the test | origin is `https://example.invalid/billet.git`, `GIT_ALLOW_PROTOCOL=file`, `PATH` has only symlinks to `sh git tr sed head awk grep` and stubs |
| Script steps 2 to 7 | not verified by a run: steps 3 to 6 are for the person; `sh -n packaging/release.sh` exit 0 |
| README describes the script and the failed tag run | README.md:472 (Releases), :499 (script), :520-526 (tag run fails: delete the tag, fix, run again) |
| Gates | see Checks run |

## Contract notes

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: no output, exit 0.
- `cargo test --locked`: 11 + 200 passed, 0 failed, exit 0. (The first run failed `loop_shows_people_only_the_usage_forms` because README had `` `blt-loop archive` ``; now `` `blt-loop archive ID...` ``.)
- `sh packaging/check-release.sh 1.4.0 v1.4.0`: exit 0.
- `cargo package --locked --allow-dirty`: exit 0 (`--allow-dirty` only because nothing is committed).

## Disputed

- README text: the contract says "when the tag run fails: nothing is published". That is true only when the run stops before `gh release create`; when only the Homebrew step fails, the release is already published. README.md:520 says "If the run of the tag fails before `gh release create`, nothing is published."
- The trial run checks that it runs on `main` and fails on another branch. The contract says the trial runs "on `main`"; this check is an addition.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b69
Branch: b69-release-1-4-0
Fingerprint: HEAD d48d1aa86f9433a816a3f3240d6ea5dcdb0b8b44 diff 2dedfa2b1c2a untracked 03a6c4651705
