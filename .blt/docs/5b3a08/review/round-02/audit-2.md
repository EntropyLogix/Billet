# Audit: B69, round 02 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B69 --extra 2` printed: `Code: matches the handoff (HEAD d48d1aa86f9433a816a3f3240d6ea5dcdb0b8b44 diff f62dc83d72b9 untracked 03a6c4651705)`. I read the worktree `/config/workspace/Billet-b69` as a diff against `main` (`git merge-base HEAD main` = `d48d1aa`), with the new files `packaging/release.sh` and `packaging/notes/v1.4.0.md`. Nothing is committed on the branch.

## Findings

### 2-1 (P3) No test shows that the script goes past the `origin` tag check when the tag is not on `origin`

- Where: `tests/cli.rs:17751-17908` (`release_script_refuses_before_network`); `packaging/release.sh:67`.
- Problem: in every case of the test the script stops before `git ls-remote`, or the tag is on `origin`. No case has all checks pass. So a check that refuses every release is not caught. Mutant MC (`git ls-remote --exit-code --tags` → `git ls-remote --tags` at `packaging/release.sh:67`; without `--exit-code`, `ls-remote` exits 0 when no ref matches) makes the script stop every release with `release: tag v1.4.0 exists on origin`, and the test passes.
- Reproduce: in a copy of the worktree, make mutant MC, `touch tests/cli.rs` (so `env!("CARGO_MANIFEST_DIR")` points to the copy), `cargo test --locked -q --test cli release_script_refuses_before_network` → `test result: ok. 1 passed`. Probe on the same mutant with a local bare `origin` with no tag, a `gh` stub that passes `gh auth status`, and stubs for `cargo` and `blt`: output `release: tag v1.4.0 exists on origin`, exit 1. The script without the mutant in the same probe prints `== Gates` and calls `cargo fmt --check`.
- Expected: a test case in which step 1 passes (on `main`, clean tree, version matches, no tag here or on `origin`, `origin` not ahead, `gh auth status` passes) shows that the script goes to the gates: for example, the first `cargo` stub call is `cargo fmt --check`. Mutant MC then makes the test fail.

### 2-2 (P3) The test for `main` behind `origin/main` does not need `git fetch`

- Where: `tests/cli.rs:17894-17904` (D2 case); `packaging/release.sh:65`.
- Problem: the test makes `origin` `main` ahead with `git push origin ahead:main` from the same repository. That push also moves the local `refs/remotes/origin/main`, so the check sees the commit without `git fetch`. Mutant MA (line `git fetch --quiet origin main || fail ...` removed) is not caught. Without the fetch, the check uses an old `origin/main` and does not see a push made from another clone; then the script goes on to the gates and to `git push` in step 3.
- Reproduce: in a copy of the worktree, delete `packaging/release.sh:65`, `touch tests/cli.rs`, `cargo test --locked -q --test cli release_script_refuses_before_network` → `test result: ok. 1 passed`. Probe: local bare `origin`, a second clone pushes one commit to `origin` `main`, local `git rev-list --count main..origin/main` is `0`; the script with mutant MA goes past step 1 (calls the `cargo` stub); the script without the mutant stops with `release: main is behind origin/main`.
- Expected: in the test, `origin` `main` is moved ahead in a way that does not change the local `origin/main` (for example, from a second clone, or by a push to the bare repository from elsewhere), and the script stops with `release: main is behind origin/main`. Mutant MA then makes the test fail.

## Verified claims

Gates and checks (run by me in `/config/workspace/Billet-b69`):

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: no output.
- `cargo test --locked -q`: `11 passed`, `200 passed`, 0 failed, exit 0.
- `sh packaging/check-release.sh 1.4.0 v1.4.0`: `release check: 1.4.0`, exit 0.

Previous decision (round 01):

- D1: the test case at `tests/cli.rs:17884-17892` pushes the tag to a bare `origin` on a local path and deletes it here; `refuses` (`tests/cli.rs:17849-17855`) asserts exit 1, the message `release: tag v1.4.0 exists on origin` and the call log `gh auth status\n`. Read and run (test passes). Mutant M12 confirmed by me (see below). The handoff Evidence row no longer says this case needs the network. Done; see 2-1 for the missing passing case.
- D2: the test case at `tests/cli.rs:17894-17904` asserts `release: main is behind origin/main`, exit 1, calls `gh auth status\n`. Mutant M13 reported by the developer; I ran mutant MB (range reversed to `origin/main..main` at `packaging/release.sh:66`): FAILED at `tests/cli.rs:17853`. Done; see 2-2 for the fetch gap.
- D3: `tests/cli.rs:17729-17739` asserts the step name, that it comes before `  release:`, `if: github.ref_type != 'tag'`, the `[ "$GITHUB_REF" = refs/heads/main ] || {` line and `exit 1`. Read against `.github/workflows/release.yml:19-26`. Mutant M11 confirmed by me. Done.
- Rejected points of round 01: not changed, as decided; I did not reopen them.

Other contract points:

- Version 1.4.0 in `Cargo.toml`, `Cargo.lock`, README install line: diff read; `check-release.sh` passes.
- `packaging/notes/v1.4.0.md`: read; it says that `blt recall --json` without a topic now gives an array of `{"topic", "value"}` objects.
- `release.yml` gives `packaging/notes/$GITHUB_REF_NAME.md` to `gh release create --notes-file` when it exists, before `--generate-notes`: diff read (`release.yml:127-133`).
- Trial run: `workflow_dispatch` added; the `release` job has `if: github.ref_type == 'tag'`, so a trial run has no `gh release create` and no Homebrew update; the build job reads the version from `Cargo.toml`. Diff read.
- `packaging/release.sh`: read against steps 1 to 7. Step 1 checks all named items; `set -eu`, `fail` and `--exit-status` stop each step on an error. My probe (stubs, local `origin`) shows the script passes step 1 and calls `cargo fmt --check` when all checks pass.
- Refusals with no network (Done when): not on `main` (`:17872`), `gh` missing (`:17868`), not logged in (`:17869`), tree changes (`:17876`, `:17879`), version (`:17882`), tag here (`:17907`), tag on `origin` (`:17884-17892`). Read and run.
- README.md Releases: the script, its steps, and what to do when the tag run fails (`README.md:518-526`). Read.
- AGENTS.md: no comments in the new code; no text for agents changed.

Mutants (each in a copy of the worktree in a temporary directory, test binary rebuilt so that it reads the copy):

| Mutant | Point | Result |
| --- | --- | --- |
| M11: `[ "$GITHUB_REF" = refs/heads/main ] ||` → `true ||` in `release.yml` | D3 | FAILED at `tests/cli.rs:17735` (caught) |
| MD: `if: github.ref_type == 'tag'` of the `release` job removed | trial run publishes nothing | FAILED at `tests/cli.rs:17723` (caught) |
| M12: `git ls-remote` condition → `false`, `packaging/release.sh:67` | D1 | FAILED at `tests/cli.rs:17853` (caught) |
| MB: `main..origin/main` → `origin/main..main`, `packaging/release.sh:66` | D2 | FAILED at `tests/cli.rs:17853` (caught) |
| MC: `--exit-code` removed from `git ls-remote`, `packaging/release.sh:67` | tag on `origin` | passed (not caught): 2-1 |
| MA: `git fetch` line removed, `packaging/release.sh:65` | `main` behind `origin/main` | passed (not caught): 2-2 |

Points without mutants: version, notes file, README and `--notes-file` are text or configuration, checked by reading and by `check-release.sh`. The other refusals (not on `main`, `gh`, tree, version, local tag): no mutants by me; this round changed only their tests' setup (handoff), and I read their assertions (exit 1, message, call log) and ran them.

Note: a first set of mutants ran with the old test binary, which still read `/config/workspace/Billet-b69` (`env!("CARGO_MANIFEST_DIR")` is fixed at build time). I did not count those results; after `touch tests/cli.rs` in the copy, I ran all mutants again. Those runs only read the worktree.

## Not verified

- Steps 3 to 6 of the script and the runs of `release.yml` on GitHub (trial run and tag run): they need the network and are for the person. A run of the trial on GitHub would confirm them.
- If `git ls-remote` fails for a network error after a good `git fetch`, the `if` at `packaging/release.sh:67` takes the error as "no tag" and the script goes on. I did not reproduce this; a `git` stub that fails only `ls-remote` would show it. The tag push in step 6 would fail on an existing tag in any case.
