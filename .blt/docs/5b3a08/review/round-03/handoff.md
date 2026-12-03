# Handoff: B69, round 03

## Summary

Fixes after round-02 decision D1 to D3. `packaging/release.sh` now stops when `git ls-remote` fails with an error. The test `release_script_refuses_before_network` has a good path of step 1, a case with `ls-remote` failing, and a "behind" case in which `origin` `main` is moved from a second clone.

## Changes

- `packaging/release.sh:67-73`: the exit status of `git ls-remote --exit-code --tags origin refs/tags/vVERSION` is kept. 0: `release: tag vVERSION exists on origin`. 2 (no match): go on. Any other status: `release: cannot list the tags on origin`, exit 1. All before the gates.
- `tests/cli.rs`, `release_script_refuses_before_network`:
  - New `git-off` directory with a `git` wrapper: `ls-remote` exits 128, other commands run the real `git`. New closure `run(ver, extra_dirs)`; `release` uses it.
  - Good path (`tests/cli.rs:17895-17897`): `gh` logged in, no tag, `origin` not ahead. Exit 1 from the `cargo` stub; calls `gh auth status\ncargo fmt --check\n`.
  - `ls-remote` error (`tests/cli.rs:17899-17906`): exit 1, `release: cannot list the tags on origin`, calls `gh auth status\n` (no `cargo`).
  - Behind (`tests/cli.rs:17918-17965`): a second clone of `origin` commits and pushes `main`. The test asserts that local `refs/remotes/origin/main` equals `main` before the run (`tests/cli.rs:17959`), then the script stops with `release: main is behind origin/main`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: stop on `ls-remote` error, message, exit 1, no `cargo` | `tests/cli.rs:17899-17906`. Mutant D1 (`*) fail ...` → `*) ;;` at `packaging/release.sh:72`) in a temp copy: `cargo test --locked -q --test cli release_script_refuses_before_network` → `FAILED`. |
| D2: good path goes to the gates, first `cargo` call is `cargo fmt --check` | `tests/cli.rs:17895-17897`. Mutant MC (`--exit-code` removed at `packaging/release.sh:68`) in a temp copy: same test → `FAILED`. |
| D3: "behind" needs `git fetch` | `tests/cli.rs:17918-17965`, assertion at `17959`. Mutant MA (`git fetch --quiet origin main` line removed) → `FAILED`. Mutant M13 (behind condition replaced with `true`) → `FAILED`. |
| No mutant: test passes | Same temp copy, script without change → `test result: ok. 1 passed`. |
| Contract: `packaging/check-release.sh 1.4.0` passes | `sh packaging/check-release.sh 1.4.0 v1.4.0` → `release check: 1.4.0`, exit 0. |
| Contract: other refusal tests (not on `main`, `gh` missing or not logged in, tree changes, version, tag here or on `origin`) | Not changed in this round; same test, `tests/cli.rs:17872-17893` and `17908-17916`, `17967-17968`; passes. |
| Contract: README, `release.yml`, notes, version | Not changed in this round (see round-01 and round-02 handoffs). |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --check`: ok.
- `cargo clippy --locked --all-targets -q -- -D warnings`: no output, ok.
- `cargo test --locked -q`: all results ok (11, 200 passed; 0 failed).
- `sh packaging/check-release.sh 1.4.0 v1.4.0`: ok.
- Mutants D1, MC, MA, M13: each made `release_script_refuses_before_network` fail; run in a temp copy outside the repository, deleted after.
- Note: a first mutant run by mistake changed `packaging/release.sh` in the worktree (the copy step failed). I restored the file to the text above and ran the test and all gates again after that; the checks above are from after the restore.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b69
Branch: b69-release-1-4-0
Fingerprint: HEAD d48d1aa86f9433a816a3f3240d6ea5dcdb0b8b44 diff 128ffa03c5d0 untracked ad7e9ebb48d4
Change: 8ef2c7147826b9edbcab1259c459969b4fc9da86
