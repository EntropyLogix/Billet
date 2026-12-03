# Audit: B69, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B69` printed: `Code: matches the handoff (HEAD d48d1aa86f9433a816a3f3240d6ea5dcdb0b8b44 diff f62dc83d72b9 untracked 03a6c4651705)`. `blt-loop status B69` after my gates and mutants printed the same line. I read `/config/workspace/Billet-b69` as a diff against `main` (`d48d1aa`), with the new files `packaging/release.sh` and `packaging/notes/v1.4.0.md`. Nothing is committed on the branch.

## Findings

### lead-1 (P2) An error of `git ls-remote` is taken as "no tag on `origin`", and the script goes on

- Where: `packaging/release.sh:67-69`.
- Problem: the contract says "Each step stops on an error". `git ls-remote --exit-code` exits 2 when no ref matches and 128 on an error (network, access). The `if` takes every non-zero exit as "the tag is not on `origin`", so after an error the script goes on to the gates and then to steps 3 to 5 (push `main`, trial run, `blt release`, seal commit, local tag) without the check.
- Reproduce: probe in a temporary directory (not in the repository): a git repository with `Cargo.toml`, `Cargo.lock`, `README.md`, `packaging/check-release.sh`, `packaging/release.sh` from the worktree, a local bare `origin` with `main` pushed, stubs for `gh` (only `gh auth status` exits 0), `cargo` and `blt` that log their calls, and a `git` wrapper first on `PATH` that prints `fatal: network` and exits 128 for `ls-remote` and runs the real `git` for all else. `sh packaging/release.sh 1.4.0 </dev/null` printed `fatal: network`, then `== Gates`; the call log was `gh auth status`, `cargo fmt --check`. With no wrapper the same probe also reaches `== Gates` (the good path).
- Expected: when `git ls-remote` fails with an error (not the "no match" exit), the script stops with a `release:` message and exit 1, and calls no `cargo`. A test shows it, with no network (for example a `git` wrapper as above), and a mutant that takes the error as "no tag" makes the test fail.

## Verified claims

Gates (run by me in `/config/workspace/Billet-b69`):

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: no output, exit 0.
- `cargo test --locked -q`: `11 passed`, `200 passed`, 0 failed.
- `sh packaging/check-release.sh 1.4.0 v1.4.0`: `release check: 1.4.0`, exit 0.

Previous decision (round 01):

- D1: `tests/cli.rs:17884-17892` pushes the tag to the local bare `origin` (`tests/cli.rs:17777-17784`), deletes it here, and `refuses` (`tests/cli.rs:17849-17855`) asserts exit 1, `release: tag v1.4.0 exists on origin`, calls `gh auth status\n`. Read and run. The handoff Evidence row no longer says this case needs the network. Done. A passing case is still missing: 2-1.
- D2: `tests/cli.rs:17894-17904`, read and run. Mutant M13 (`[ "$(git rev-list ...)" = 0 ] ||` → `true ||`, `packaging/release.sh:66`): FAILED at `tests/cli.rs:17853` (caught, my run). Done. The fetch is not tested: 2-2.
- D3: `tests/cli.rs:17729-17739` against `.github/workflows/release.yml:19-26`, read. Auditor 2 ran mutant M11 (caught); I did not repeat it. Done.
- Rejected points of round 01: no change in this round, as decided.

Other contract points (read in the diff):

- Version 1.4.0 in `Cargo.toml`, `Cargo.lock`, README install line: `check-release.sh` passes.
- `packaging/notes/v1.4.0.md` says that `blt recall --json` without a topic gives an array of `{"topic", "value"}` objects. `release.yml:128-133` gives `packaging/notes/$GITHUB_REF_NAME.md`, when it exists, to `gh release create --notes-file` before `--generate-notes`.
- Trial run: `workflow_dispatch`; the `release` job has `if: github.ref_type == 'tag'`; the build job reads the version from `Cargo.toml`; the tag checks run only for a tag.
- `packaging/release.sh` steps 1 to 7 against the contract: all step-1 checks are there; `set -eu`, `fail` and `gh run watch --exit-status` stop the steps; `ci.yml` runs on push to `main`; `gh run list` has `--commit` and `--event` (gh 2.45.0 help). Step 7: `blt list --release 1.3.1` prints the ID first on each line, as `awk '{print $1}'` needs.
- README.md Releases: the script, its steps, and what to do when the tag run fails. Read.
- Refusals in Done when (not on `main`, `gh` missing, not logged in, tree changes, version, tag here, tag on `origin`): read and run.
- `Contract notes:`: the contract has no `Contract notes:` IDs; the handoff section is empty. No finding.
- AGENTS.md: no comments in new code; no text for agents changed.

Mutants (copy of the worktree in a temporary directory, own `CARGO_TARGET_DIR`, so `CARGO_MANIFEST_DIR` is the copy; `cargo test --locked -q --test cli release_script_refuses_before_network`):

| Mutant | Point | Result |
| --- | --- | --- |
| M13: behind check → `true ||`, `packaging/release.sh:66` | D2 | FAILED at `tests/cli.rs:17853` (caught) |
| MC: `--exit-code` removed, `packaging/release.sh:67` | tag on `origin` | passed (not caught): confirms 2-1 |
| MA: `git fetch` line removed, `packaging/release.sh:65` | `main` behind `origin/main` | passed (not caught): confirms 2-2 |

No mutants by me for the version, notes, README and `--notes-file` (text and configuration, checked by reading and `check-release.sh`), or for the refusals not changed in this round (auditor 2 and the developer ran mutants on D1 to D3; their assertions read by me).

## Not verified

- Steps 3 to 6 and the runs of `release.yml` on GitHub: they need the network and are for the person. The trial run on GitHub would confirm them.
