# Handoff: B82, round 01

## Summary

`Cargo.toml` now has `homepage = "https://billet.entropylogix.com/"`. All gates pass. The change is not committed.

## Changes

- `Cargo.toml:9`: `homepage` changed from `https://github.com/EntropyLogix/Billet#readme` to `https://billet.entropylogix.com/`. No other file changed (`git status --short` shows only ` M Cargo.toml`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Set `homepage = "https://billet.entropylogix.com/"` | `git diff` shows one line changed in `Cargo.toml:9`: `-homepage = "https://github.com/EntropyLogix/Billet#readme"` / `+homepage = "https://billet.entropylogix.com/"` |
| Old link is gone | `grep -rn 'Billet#readme'` on `*.toml`, `*.md`, `*.rs` outside `.blt`: no match |
| `cargo publish --dry-run --locked` passes with no `redundant_homepage` warning | `cargo publish --dry-run --locked --allow-dirty`: exit 0. Warnings: `crate blt@1.4.2 already exists on crates.io index`, `ignoring test cli as tests/cli.rs is not included in the published package`, `aborting upload due to dry run`. No `redundant_homepage` warning. `--allow-dirty` is needed because the change is not committed. |
| crates.io shows the new link after the next publish | not verified: needs a publish, which a person does |

## Contract notes

None.

## Checks run

- `cargo fmt --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked`: exit 0; 210 + 11 tests pass, 0 fail
- `cargo publish --dry-run --locked --allow-dirty`: exit 0 (packages and builds the crate; covers `cargo package --locked`)

## Disputed

None.

## Unrelated problems recorded

None. The two dry-run warnings (version 1.4.2 already on crates.io, `tests/cli.rs` not in the package) were there before this change and are release work, not B82.

Worktree: /config/workspace/Billet-b82
Branch: b82-point-the-crate-homepage-to-the-billet-site
Fingerprint: HEAD 1d19a2f0669c93c698c93ec58e9cff79514edc7f diff bf0532d17ce6 untracked e69de29bb2d1
Change: 7dcb2336f88febb1fe9f6ee6000d674e5e8d991d
