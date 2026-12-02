# Handoff: B51, round 01

## Summary

Billet is ready for release 1.3.0: the version is 1.3.0 in `Cargo.toml`, `Cargo.lock` and the source install line of `README.md`, as for 1.2.0. All checks of the README release checklist that are not for the person pass. The tag, `blt release 1.3.0` and the push are for the person.

## Changes

- `Cargo.toml`: `version = "1.3.0"`.
- `Cargo.lock`: package `billet` version `1.3.0` (`cargo update -p billet --offline`; no other package changed).
- `README.md:102`: `cargo install --locked --git https://github.com/EntropyLogix/Billet --tag v1.3.0`.
- No changelog file: the repository has none, and `.github/workflows/release.yml` makes the notes with `gh release create --generate-notes` (README.md:500).
- `packaging/homebrew/formula.sh` takes the version as an argument; no change.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Bump the version | `packaging/check-release.sh 1.3.0 v1.3.0` → `release check: 1.3.0` (checks Cargo.toml, Cargo.lock, README.md and the tag name; the release workflow runs the same script); `target/debug/blt --version` → `blt 1.3.0` |
| Update packaging as for 1.2.0 | `git show 78433cd --stat` (Prepare release 1.2.0) changed only Cargo.toml, Cargo.lock and README.md; this round changes the same three files |
| Release checklist, checks | `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` 11 + 158 passed; `cargo package --locked --allow-dirty` → `Packaging billet v1.3.0`, `Verifying billet v1.3.0`, exit 0 (`--allow-dirty` only because the change is not committed) |
| Scope is the dependencies | `blt show B51`: depends on B45, B46, B47, B48, B49, B50, all closed. Closed issues with no `release` now: B45 B46 B47 B48 B49 B50 (from `blt show ID --json`), so `blt release 1.3.0` seals exactly these, and B51 if it is closed first |
| Tag `v1.3.0` | not verified: for the person |
| `blt release 1.3.0` | not verified: for the person |

## Checks run

In `/config/workspace/Billet-b51`:

- `cargo fmt --check` → exit 0
- `cargo clippy -q --locked --all-targets -- -D warnings` → exit 0, no output
- `cargo test -q --locked` → exit 0; 11 + 158 passed, 0 failed
- `cargo package --locked --allow-dirty` → exit 0
- `packaging/check-release.sh 1.3.0 v1.3.0` → `release check: 1.3.0`

## Disputed

- The contract asks to tag and run `blt release 1.3.0`. The dev role does not tag or release; the person does it after the commit, by the README checklist: `blt release 1.3.0`, `blt list --release 1.3.0`, `git tag v1.3.0`, `git push origin v1.3.0`.
- The crew header named the main checkout as the worktree; AGENTS.md comes first and needs a linked worktree, so the work is in `../Billet-b51`, branch `b51`, made from `main` at ec9ffc2.

## Unrelated problems recorded

None. `cargo package` warns "manifest has no documentation, homepage or repository"; it does not stop packaging and is not in this contract.

Worktree: /config/workspace/Billet-b51
Branch: b51
Fingerprint: HEAD ec9ffc270728c67049a0813625a9470c29631bdd diff c8397c6d7e55 untracked e69de29bb2d1
Change: 94914f7e93b5e8eba42fd4d51127fd58a43bb604
