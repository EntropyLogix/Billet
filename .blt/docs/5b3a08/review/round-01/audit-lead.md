# Audit: B69, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` line from `blt-loop audit B69`: matches the handoff (HEAD d48d1aa86f9433a816a3f3240d6ea5dcdb0b8b44 diff 2dedfa2b1c2a untracked 03a6c4651705). I read `/config/workspace/Billet-b69` as a diff against `main` (d48d1aa) and the new files `packaging/release.sh`, `packaging/notes/v1.4.0.md`. I changed nothing in the worktree; mutants and probes ran in a copy under `/config/workspace/Billet/tmp/b69-lead` (deleted at the end).

## Findings

### lead-1 (P3) The refusal when `main` is behind `origin/main` has no test

- Where: `packaging/release.sh:65` (`git rev-list --count main..origin/main`); `tests/cli.rs:17839-17857`.
- Problem: step 1 of the contract says the script stops when `main` is behind `origin/main`. No test shows it. Mutant M13 (the condition replaced with `true ||`) is not caught. The case needs no network: a local-path `origin` and a `gh` stub that passes `gh auth status` reach the check (the same fixture as 2-1).
- Reproduce: in a copy of the worktree, `sed -i 's/\[ "$(git rev-list --count main..origin\/main)" = 0 \] ||/true ||/' packaging/release.sh`, then `cargo test --locked -q --test cli release_` → 6 passed.
- Expected: a test shows `release: main is behind origin/main`, exit 1, with a local-path `origin` one commit ahead of `main`, and no call other than `gh auth status`; mutant M13 then fails it.

## Verified claims

- Gates, run by me in the worktree: `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0, no output; `cargo test --locked -q` 11 + 200 passed, 0 failed, exit 0.
- Version: the diff changes `Cargo.toml`, `Cargo.lock` and the README install line to 1.4.0; `tests/cli.rs` release tests pass; `packaging/check-release.sh` read: with one argument it checks the three files; the script also passes the tag `vVERSION`, which always matches.
- `packaging/notes/v1.4.0.md` read: it says the `recall --json` change. Auditor 2 checked the old and new output; I did not repeat it.
- `release.yml` diff read: `workflow_dispatch` trigger; tag steps get `if: github.ref_type == 'tag'`; a trial run runs `check-release.sh` with the version from `Cargo.toml`; the build job names archives with that version; the release job has `if: github.ref_type == 'tag'`; `--notes-file packaging/notes/$GITHUB_REF_NAME.md` comes before `--generate-notes` only when the file exists. A tag run is the same as before, except the archive version now comes from `Cargo.toml`, which the test job checks against the tag before `build` runs.
- `packaging/release.sh` read in full: steps 1 to 7 in the contract order, `set -eu`, every check ends with `release: ...` and exit 1. Step 6 skips an earlier `release.yml` push run of the same commit, so a run again after a deleted tag waits for the new run. `gh run list` in gh 2.45.0 has `--commit`, `--event`, `--workflow` (`gh run list --help`).
- Step 7: `blt list --release 1.3.1` gives one row per issue with the ID first, no header, so `awk '{print $1}'` gives IDs. With no issues (`blt list --release 9.9.9`) the output is empty and the line is `Next: blt-loop archive` with no IDs; for 1.4.0 the release has issues, so this does not matter now.
- Probe (local bare `origin` with tag `v1.4.0` only there, `gh` stub exit 0, `cargo` and `blt` stubs): `sh packaging/release.sh 1.4.0` → `release: tag v1.4.0 exists on origin`, exit 1, only call `gh auth status`. So 2-1 is right: the case needs no network.
- Mutants, in the copy, each with `cargo test --locked -q --test cli release_`:
  - M14 tree check replaced with `true ||`: killed (shows the copy's files are used).
  - M12 `origin` tag check replaced with `false`: survived (2-1).
  - M13 behind check replaced with `true ||`: survived (lead-1).
  - M11 trial-run `main` check replaced with `true ||`: survived (2-2).
  - Auditor 2 reports M1 to M10 killed; I checked M14 only of those kinds.
- Points without mutants: version, notes file and README text (text and configuration, checked by reading and by the tests above).
- README.md, Releases, read in the diff: the checklist is replaced with the script, its 7 steps, the failed tag run (two commands to delete the tag, fix, run again), and the notes file.
- Contract notes: the issue description has no `Contract notes:` IDs; the empty section in the handoff is right.
- Report 2: 2-1 and 2-2 reproduced (probe and mutants above).
- Disputed 1: in `release.yml` the Homebrew step runs after `gh release create`, so "nothing is published" holds only for a failure before it. The README text "fails before `gh release create`" is right and keeps the contract's advice.
- Disputed 2: the step that fails a trial run off `main` makes "on `main`" true; it publishes nothing and changes no tag run.

## Not verified

- Runs on GitHub: a `workflow_dispatch` trial run on `main` and a tag run. A real run would confirm them.
- That `gh run list --commit SHA --event push` finds the run of an annotated tag by the commit SHA. A real tag run would confirm it.
- When the person answers `n` at step 6, the seal commit and the local tag stay; a run again then stops at `tag vVERSION exists`. I read this in the code; I did not run it. The contract does not say what must happen here.
