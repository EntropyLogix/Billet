# Audit: B69, round 01 (2)

## Verdict

changes needed

## Code state

`Code:` line from `blt-loop audit B69 --extra 2`: matches the handoff (HEAD d48d1aa86f9433a816a3f3240d6ea5dcdb0b8b44 diff 2dedfa2b1c2a untracked 03a6c4651705). I read the code in `/config/workspace/Billet-b69` as a diff against `main` (merge base d48d1aa), with the new files `packaging/release.sh` and `packaging/notes/v1.4.0.md`. I changed nothing in the worktree; mutants and probes ran in a copy under `/config/workspace/Billet/tmp/` (ignored).

## Findings

### 2-1 (P3) The refusal for a tag on `origin` has no test, and the handoff reason "needs the network" is not true

- Where: `packaging/release.sh:66-68` (`git ls-remote --exit-code --tags origin ...`); `tests/cli.rs:17856` tests only a local tag; handoff, Evidence row "tag exists": "The check of the tag on `origin` needs the network; not tested".
- Problem: step 1 of the contract says "no tag `vVERSION` exists here or on `origin`", and Done when says tests show the refusal "when ... the tag exists". Only the local tag is tested. The `origin` check needs no network: with `origin` as a bare repository on a local path and a `gh` stub that passes `gh auth status`, the script reaches the check. Mutant M12 (the `ls-remote` condition replaced with `false`) is not caught: `cargo test --locked --test cli release_` passes. The same holds for the "main is behind origin/main" check (mutant M13 not caught); that case is not in Done when, so it is only a note here.
- Reproduce: in a temp dir, `git init --bare origin.git`; a repo on `main` with the worktree's `Cargo.toml`, `Cargo.lock`, `README.md`, `packaging/check-release.sh`, `packaging/release.sh`, pushed to `origin.git`; push a tag `v1.4.0` to `origin.git` only; a `gh` stub that exits 0. `PATH=stubs:$PATH sh packaging/release.sh 1.4.0 </dev/null` → `release: tag v1.4.0 exists on origin`, exit 1, the only `gh` call is `gh auth status`. So the case can be tested without network, but no test does it.
- Expected: `release_script_refuses_before_network` (or a new test) also shows the refusal when the tag exists only on a local-path `origin`, with `gh auth status` stubbed to pass; and the handoff does not say this needs the network.

### 2-2 (P3) The trial-run check for `main` in `release.yml` is not tested

- Where: `.github/workflows/release.yml:19-26` (step "Check that a trial run is on main"); `tests/cli.rs:17715-17736`.
- Problem: mutant M11 (`[ "$GITHUB_REF" = refs/heads/main ] ||` replaced with `true ||`) is not caught by `cargo test --locked --test cli release_`. The step is the developer's addition (handoff, Disputed), but it is what makes a trial run "on `main`" as the contract says. The other workflow points (the `if` of the release job, the notes file) are asserted; this one is not.
- Reproduce: in a copy of the worktree, make the change above and run `cargo test --locked --test cli release_` → 6 passed.
- Expected: if the lead keeps the step, the workflow test asserts it (as it asserts the `if` of the release job); if not, the step goes.

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0, no output; `cargo test --locked` 11 + 200 passed, 0 failed, exit 0.
- Version 1.4.0: `sh packaging/check-release.sh 1.4.0` → `release check: 1.4.0`, exit 0. The diff changes `Cargo.toml`, `Cargo.lock` and the README install line only, the same three files as `git show --stat 8f9a003` (Release 1.3.1). No `1.3.1` left in those lines.
- `packaging/notes/v1.4.0.md`: text is correct. Probe in a temp registry with the worktree's `target/debug/blt`: `blt remember build "cargo build"`, `blt recall --json` → `[{"topic":"build","value":"cargo build"}]`. `git show v1.3.1:src/commands.rs`, `cmd_recall`: without a topic it gave an array of topic names.
- `release.yml`: `yaml.safe_load` → triggers `push`, `workflow_dispatch`; jobs `test`, `build` (needs `test`), `release` (needs `build`, `if: github.ref_type == 'tag'`). The release job checks out the repo, so `packaging/notes/$GITHUB_REF_NAME.md` is there; `--notes-file` comes before `--generate-notes`; with no file, the empty bash array adds nothing (the default `bash -e` shell has no `-u`). Tag steps are unchanged except their `if`; the build job takes the version from `Cargo.toml`, which the tag run checks against the tag before `build` runs. Not run on GitHub.
- `packaging/release.sh`, mode 755, `dash -n` passes. End-to-end probe in a sandbox (local bare `origin`, stubs for `gh`, `cargo`, `blt`, answers `y`): steps 1 to 7 run in the contract order; calls: `gh auth status`, the four cargo gates, `gh run watch` of the `ci` run of the pushed commit, `gh workflow run release.yml --ref main` and a watch of the new run id (not the old one), `blt release 1.4.0`, commit "Seal release 1.4.0", annotated tag, `git push --atomic origin main refs/tags/v1.4.0`, watch of the tag run, `gh release view v1.4.0`, then `Next: blt-loop archive B1 B2`. Answer `n` at step 3 → `release: stopped: ... not confirmed`, exit 1, nothing pushed. `main` behind `origin/main` → `release: main is behind origin/main`, exit 1.
- Run again after a failed tag run (README advice): `blt release 1.4.0` twice in a temp registry → second run prints `nothing sealed`, exit 0; the script then makes no empty commit (`git diff --cached --quiet`). So the advice works.
- Refusal tests (`tests/cli.rs:17839-17857`) read and run; mutants in a copy, each running `cargo test --locked --test cli release_` (a control mutant, the notes file removed, failed at `tests/cli.rs:17732`, so the copy's files are used):
  - M1 tree check removed: killed. M2 `--untracked-files=no`: killed. M3 local tag check removed: killed. M4 any branch accepted: killed. M5 `gh auth status` removed: killed. M6 `check-release.sh` removed: killed. M7 `gh` not in the tool loop: killed. M10 `gh auth status` before the local checks: killed (the local refusals then call `gh`).
  - M8 `if` of the release job removed: killed. M9 notes array removed: killed.
  - M11 trial-run `main` check removed: survived (2-2). M12 `origin` tag check removed: survived (2-1). M13 behind check removed: survived (note in 2-1).
- No network in the test: origin `https://example.invalid/billet.git`, `GIT_ALLOW_PROTOCOL=file`, `PATH` with only symlinks and stubs; every refusal is before `git fetch`. Confirmed by reading `tests/cli.rs:17738-17857` and the order in `packaging/release.sh:53-68`.
- README.md, Releases (lines 496-531): the checklist is replaced with the script and its 7 steps, the failed tag run (delete the tag with the two commands, fix, run again), and the notes file. No other document has the old checklist (`grep` for `checklist`, `git tag v`, `generate-notes`, `check-release`).
- Disputed 1 (README says "fails before `gh release create`"): in `release.yml` the Homebrew step comes after `gh release create`, so when only it fails the release is published; the README text is accurate. It differs from the contract words; for the lead.
- Disputed 2 (trial-run branch check): see 2-2.
- AGENTS.md: no comments in the new code or tests; script messages are short and plain.

## Not verified

- The workflow on GitHub: a `workflow_dispatch` run on `main` and a tag run. Needs a real run.
- `gh run list --workflow W --event E --commit SHA` finds the tag run of an annotated tag by the peeled commit SHA, and the trial run by the `main` commit. My stubs only take this as given; a real `gh` run on the repository would confirm it.
- `git fetch origin main` updates `origin/main` with the person's remote config (it did with a default clone in my probe).
