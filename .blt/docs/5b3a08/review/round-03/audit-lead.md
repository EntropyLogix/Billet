# Audit: B69, round 03 (lead)

## Verdict

no findings

## Code state

`blt-loop audit B69` and `blt-loop status B69` (after the mutants) printed `Code: matches the handoff (HEAD d48d1aa86f9433a816a3f3240d6ea5dcdb0b8b44 diff 128ffa03c5d0 untracked ad7e9ebb48d4)`. Base: `main` at `d48d1aa` (HEAD); the work is the uncommitted diff plus the new `packaging/notes/` and `packaging/release.sh`. I read the code in `/config/workspace/Billet-b69` and changed nothing there.

## Findings

None.

## Verified claims

Gates (run in the worktree):

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0, no output.
- `cargo test --locked -q`: `11 passed`, `200 passed`, 0 failed.
- `sh packaging/check-release.sh 1.4.0`: `release check: 1.4.0`, exit 0.

Round-02 decision:

- D1 (stop on `git ls-remote` error): done. Read `packaging/release.sh:67-73`: status 0 → `tag ... exists on origin`; 2 → go on; other → `fail "cannot list the tags on origin"` (exit 1), before `step "Gates"`. Test `tests/cli.rs:17899-17906`: the `git-off` wrapper (`tests/cli.rs:17830-17841`) exits 128 for `ls-remote`; asserts exit 1, the message, and calls `gh auth status\n` (no `cargo`).
- D2 (good path of step 1): done. `tests/cli.rs:17895-17897` asserts exit 1 from the `cargo` stub and calls `gh auth status\ncargo fmt --check\n`.
- D3 ("behind" needs `git fetch`): done. `tests/cli.rs:17918-17950`: a second clone commits and pushes `main`; `tests/cli.rs:17959` asserts local `refs/remotes/origin/main` equals `main` before the run; then `release: main is behind origin/main` (`tests/cli.rs:17960-17965`).
- Mutants of D1 to D3 (D1, D1b, MC, MA, M13): run by auditor 2 (`audit-2.md`), all caught. I did not repeat them; I made other mutants below.

Contract points:

- Version: `Cargo.toml`, `Cargo.lock`, README source line `--tag v1.4.0` (read the diff); `check-release.sh 1.4.0` passes.
- `packaging/notes/v1.4.0.md`: read; says `blt recall --json` without a topic gives an array of `{"topic", "value"}` objects.
- `release.yml`: read the diff. `workflow_dispatch` added; trial run checks `refs/heads/main`, takes the version from `Cargo.toml`, runs test and build; job `release` (with `gh release create` and the Homebrew step) has `if: github.ref_type == 'tag'`; `--notes-file packaging/notes/$GITHUB_REF_NAME.md` when the file exists, before `--generate-notes`. Tag steps unchanged except `if: github.ref_type == 'tag'` and the version from `Cargo.toml` (the tag run checks that it equals the tag). Test `release_workflow_trial_run_publishes_nothing` passes.
- `packaging/release.sh` steps 1 to 7: read `packaging/release.sh:51-110`; every step of the contract is there in order; `set -eu` stops on errors; `ask` stops on any answer but `y`/`Y`. Step 7 probe: `blt list --release 1.3.1 | awk '{print $1}' | tr '\n' ' '` gives `B52 B53 B54 ` (IDs only).
- README Releases: read the diff; the script, its seven steps, and on a failed tag run `git push --delete origin v1.3.0` and `git tag -d v1.3.0`, then run again.
- Done-when refusal tests: `tests/cli.rs:17879-17893`, `17908-17916`, `17967-17968`: `gh` missing, `gh` not logged in, not on `main`, untracked and changed file, version, tag on `origin`, tag here. `PATH` holds only the stub directory; `cargo` and `blt` are stubs; `origin` is a local bare repository (`GIT_ALLOW_PROTOCOL=file`). No network.

Mutants (each in a copy of the worktree in `/config/workspace/Billet/tmp/b69-r03-lead`, deleted after; test `cargo test --locked -q --test cli release_script_refuses_before_network`; unmutated copy: `ok. 1 passed`):

| Mutant (`packaging/release.sh`) | Result |
| --- | --- |
| MU: `git status --porcelain` → `--untracked-files=no` | FAILED, `tests/cli.rs:17864` |
| MB: `[ "$branch" = main ]` → `[ -n "$branch" ]` | FAILED, `tests/cli.rs:17864` |
| MV: version check `\|\| fail ...` → `\|\| true` | FAILED, `tests/cli.rs:17864` |
| MG: `gh` taken out of the tool list | FAILED, `tests/cli.rs:17864` |
| MT: local tag check → `if false && ...` | FAILED, `tests/cli.rs:17864` |

Points without mutants, and why: version, notes, README (text or configuration; checked by reading and `check-release.sh`); `release.yml` (configuration; read, and its test passes); steps 2 to 7 of the script (the contract says the developer does not run steps 3 to 6; checked by reading).

## Not verified

- Steps 3 to 7 of `packaging/release.sh` against GitHub (`gh run list`/`gh run watch` finding the right run, `gh workflow run`, the atomic push of `main` and the tag): a real run of `packaging/release.sh 1.4.0` by the person would confirm them.
- The `release.yml` trial run on GitHub Actions: needs a real `workflow_dispatch` run on `main`.
