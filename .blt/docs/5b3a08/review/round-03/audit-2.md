# Audit: B69, round 03 (2)

## Verdict

no findings

## Code state

`blt-loop audit B69 --extra 2` printed `Code: matches the handoff (HEAD d48d1aa86f9433a816a3f3240d6ea5dcdb0b8b44 diff 128ffa03c5d0 untracked ad7e9ebb48d4)`. Base: `git merge-base HEAD main` = `d48d1aa` (HEAD); work is the uncommitted diff plus `packaging/notes/` and `packaging/release.sh`. I read the code in `/config/workspace/Billet-b69` and changed nothing there.

## Findings

None.

## Verified claims

Gates (run in the worktree):

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0, no output.
- `cargo test --locked -q`: exit 0; `11 passed`, `200 passed`, 0 failed.
- `sh packaging/check-release.sh 1.4.0 v1.4.0`: `release check: 1.4.0`, exit 0.

Round-02 decision:

- D1 (stop on `git ls-remote` error): done. Read `packaging/release.sh:67-73`: status 0 → `tag ... exists on origin`, 2 → go on, other → `release: cannot list the tags on origin`, exit 1, before `step "Gates"`. Test `tests/cli.rs:17899-17906`: `git-off` wrapper exits 128 for `ls-remote`; asserts exit 1, the message, calls `gh auth status\n` only (no `cargo`).
- D2 (good path of step 1): done. `tests/cli.rs:17895-17897` asserts calls `gh auth status\ncargo fmt --check\n`.
- D3 ("behind" needs `git fetch`): done. `tests/cli.rs:17918-17965`: a second clone pushes `main`; `tests/cli.rs:17959` asserts local `refs/remotes/origin/main` equals `main` before the run; then `release: main is behind origin/main`.

Mutants (each in a copy of the worktree in `/config/workspace/Billet/tmp/b69-r03-a2`, test `cargo test --locked -q --test cli release_script_refuses_before_network`; unmutated copy: `ok. 1 passed`):

| Mutant (`packaging/release.sh`) | Result |
| --- | --- |
| D1: `*) fail "cannot list the tags on origin" ;;` → `*) ;;` | FAILED, panic at `tests/cli.rs:17902` (message) |
| D1b: `\|\| status=$?` → `\|\| status=2` (error taken as no tag) | FAILED |
| MC: `--exit-code` removed | FAILED, panic at `tests/cli.rs:17897` (calls `gh auth status\n`, no `cargo fmt --check`) |
| MA: `git fetch --quiet origin main` line removed | FAILED, "behind" case got `tag v1.4.0 exists on origin` |
| M13: behind check replaced with `true` | FAILED, same as MA |
| `2) ;;` → `2) fail` | FAILED |
| ls-remote pattern `refs/tags/$tag` → `refs/tags/$version` | FAILED |
| range `main..origin/main` → `origin/main..main` | FAILED |
| `gh auth status` check replaced with `:` | FAILED |

Probe (not a mutant): script copy in a new repository whose `origin` path does not exist, `gh` stub logged in, `cargo` and `blt` stubs: output `release: cannot fetch origin main`, exit 1, only call `gh auth status`. So with no network, step 1 stops before the gates.

Points without mutants, and why:

- Version 1.4.0 in `Cargo.toml`, `Cargo.lock`, README source line: configuration; checked by `packaging/check-release.sh 1.4.0` (above).
- `packaging/notes/v1.4.0.md`: text; read it, it says `blt recall --json` without a topic gives an array of `{"topic", "value"}` objects.
- `release.yml` `workflow_dispatch`, trial-run main check, `--notes-file`: configuration; read the diff, and `release_workflow_trial_run_publishes_nothing` passes in the full suite. Not changed in this round per handoff.
- README Releases (script steps, delete the tag on a failed tag run): text; read the diff, it has both `git push --delete origin vVERSION` and `git tag -d vVERSION` (example version 1.3.0).
- Other refusal cases (not on `main`, `gh` missing or not logged in, tree changes, version, tag here or on `origin`): same test, passes; not changed in this round.

## Not verified

- Steps 3 to 7 of `packaging/release.sh` (push, `gh run watch`, `gh workflow run`, `blt release`, tag push, `Next:` line): the contract says the developer does not run them; they need GitHub. A real run of `packaging/release.sh 1.4.0` by the person would confirm them.
- The `release.yml` trial run on GitHub Actions: needs a real `workflow_dispatch` run on `main`.
