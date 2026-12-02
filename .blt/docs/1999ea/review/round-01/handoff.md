# Handoff: B54, round 01

## Summary

Billet is ready for release 1.3.1: the version is 1.3.1 in `Cargo.toml`, `Cargo.lock` and the source install line of `README.md`, as for 1.3.0. All checks of the README release checklist that are not for the person pass. The tag, `blt release 1.3.1` and the push are for the person.

## Changes

- `Cargo.toml:3`: `version = "1.3.1"`.
- `Cargo.lock`: package `billet` version `1.3.1` (`cargo update -p billet --offline` → `Updating billet v1.3.0 -> v1.3.1`; no other package changed).
- `README.md:102`: `cargo install --locked --git https://github.com/EntropyLogix/Billet --tag v1.3.1`.
- README examples with `1.3.0` (`README.md:469`, `:494-497`) are examples of the release steps; 1.3.0 did not change them either (`git show ca1d1e1` changes only `README.md:102`). Not changed.
- No changelog file: the repository has none; `.github/workflows/release.yml` makes the notes with `gh release create --generate-notes` (`README.md:500-501`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Bump the version | `packaging/check-release.sh 1.3.1 v1.3.1` → `release check: 1.3.1`, exit 0; `target/debug/blt --version` → `blt 1.3.1` |
| Update packaging as for 1.3.0 | `git show ca1d1e1 --stat` (Release 1.3.0) changed only Cargo.toml, Cargo.lock and README.md; `git diff --stat` here changes the same three files, one line each |
| Release checklist, checks | `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` 11 + 159 passed; `cargo package --locked --allow-dirty` → `Packaging billet v1.3.1`, `Verifying billet v1.3.1`, exit 0 (`--allow-dirty` only because the change is not committed) |
| Scope is the dependencies | `blt show B54`: `depends_on: [B52, B53]`, both closed. Closed issues with no `release:` line in `.blt/closed/*.md`: only B52 and B53, so `blt release 1.3.1` seals exactly these, and B54 if it is closed first |
| Tag `v1.3.1` | not verified: for the person |
| `blt release 1.3.1` | not verified: for the person |

## Checks run

In `/config/workspace/Billet-b54`:

- `cargo fmt --check` → exit 0
- `cargo clippy -q --locked --all-targets -- -D warnings` → exit 0, no output
- `cargo test -q --locked` → exit 0; 11 + 159 passed, 0 failed
- `cargo package --locked --allow-dirty` → exit 0
- `packaging/check-release.sh 1.3.1 v1.3.1` → `release check: 1.3.1`

## Disputed

- The contract asks to tag and run `blt release 1.3.1`. The dev role does not tag or release; the person does it after the commit, by the README checklist: `blt release 1.3.1`, `blt list --release 1.3.1`, `git tag v1.3.1`, `git push origin v1.3.1`.
- The loop header named the main checkout as the worktree; AGENTS.md comes first and needs a linked worktree, so the work is in `../Billet-b54`, branch `b54`, made from `main` at e424f09.

## Unrelated problems recorded

None. `cargo package` warns "manifest has no documentation, homepage or repository"; it does not stop packaging, is not in this contract, and was already noted for 1.3.0.

Worktree: /config/workspace/Billet-b54
Branch: b54
Fingerprint: HEAD e424f0968049e3a6fb74541b07430d21d7c52f17 diff f6e92f516090 untracked e69de29bb2d1
Change: 9c25d330609e5fc3af1074042ab51e5a26fa8189
