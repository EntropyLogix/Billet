# Archive: B78

## Work

The crate is published on crates.io as `blt` (`cargo install --locked blt`). `Cargo.toml` has package `name = "blt"`, with `[lib] name = "billet"` and `[[bin]] name = "blt"` kept; it adds `repository`, `homepage`, `readme`, 5 `keywords`, `categories`, and `include` with only `/src/**`, `/README.md`, `/SPEC.md`, `/LICENSE`, `/licenses/**`. README names the crates.io install; `SPEC.md` names the package `blt`. `packaging/release.sh` stops before `git fetch` when there is no crates.io token (`$CARGO_HOME/credentials.toml` or `CARGO_REGISTRY_TOKEN`). After the GitHub release it asks, then runs `cargo publish --locked`. A no answer or a failed publish keeps the tag and the release, and prints the command to run later. Tests check the token stop before `git fetch` and no publish without a yes. The first publish was release 1.4.2.

## Decisions

- Crate name `blt`: `billet` is taken on crates.io, and `blt` is the command name.
- First publish in release 1.4.2, not 1.4.1: the published `Cargo.toml` must match the tag.
- Trusted Publishing from GitHub Actions is not in scope: a local token is enough for now.

## Rejected points

- `homepage` is the README anchor, not the repository URL: the same URL gives the cargo warning `redundant_homepage`.
- `include` patterns start with `/`: without it, `README.md` also takes `loop/README.md`.
- A test for the default stop message of `ask`: it is message text, not a contract point; the script still stops and pushes nothing.

## Commits

4a33acb Publish blt to crates.io

## Full documents

Full documents commit: b88c845c4988eb93df76a9cbf211b59ef7043197
git show 'b88c845c4988eb93df76a9cbf211b59ef7043197:.blt/docs/60e8d7/review/round-01/audit-2.md'
git show 'b88c845c4988eb93df76a9cbf211b59ef7043197:.blt/docs/60e8d7/review/round-01/audit-lead.md'
git show 'b88c845c4988eb93df76a9cbf211b59ef7043197:.blt/docs/60e8d7/review/round-01/decision.md'
git show 'b88c845c4988eb93df76a9cbf211b59ef7043197:.blt/docs/60e8d7/review/round-01/handoff.md'
git show 'b88c845c4988eb93df76a9cbf211b59ef7043197:.blt/docs/60e8d7/review/round-02/audit-2.md'
git show 'b88c845c4988eb93df76a9cbf211b59ef7043197:.blt/docs/60e8d7/review/round-02/audit-lead.md'
git show 'b88c845c4988eb93df76a9cbf211b59ef7043197:.blt/docs/60e8d7/review/round-02/decision.md'
git show 'b88c845c4988eb93df76a9cbf211b59ef7043197:.blt/docs/60e8d7/review/round-02/handoff.md'
git show 'b88c845c4988eb93df76a9cbf211b59ef7043197:.blt/docs/60e8d7/sessions.jsonl'
