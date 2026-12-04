# Audit: B82, round 01 (lead)

## Verdict

accepted: no findings.

## Code state

`blt-loop audit B82`: `Code: matches the handoff (HEAD 1d19a2f diff bf0532d17ce6 untracked e69de29bb2d1)`. Base is `main` at `1d19a2f` (`git merge-base HEAD main`). `git status --short` in the worktree: only ` M Cargo.toml`. The change is not committed.

## Findings

None.

## Verified claims

- Contract point 1, `homepage = "https://billet.entropylogix.com/"`: `git diff` in the worktree shows one changed line, `Cargo.toml:9`, from `https://github.com/EntropyLogix/Billet#readme` to `https://billet.entropylogix.com/` (read). `repository` stays `https://github.com/EntropyLogix/Billet`.
- Old link gone: `grep -rn 'Billet#readme'` on `*.toml`, `*.md`, `*.rs`, `*.html`, `*.yml` outside `.blt` and `target`: no match. The new URL is the same as `canonical` and `og:url` in `site/index.html:10,12`.
- Contract point 3, `cargo publish --dry-run --locked --allow-dirty`: exit 0. Warnings: `crate blt@1.4.2 already exists on crates.io index`, `ignoring test cli ...`, `aborting upload due to dry run`. No `redundant_homepage` warning.
- `redundant_homepage` with the lint on (probe): the lint is `allow` by default in cargo 1.100 and shows in `cargo check`, not in `cargo package`. In a copy of the worktree with `[lints.cargo] redundant_homepage = "warn"` added, `cargo check --locked`: exit 0, no warning. Control: the same copy with `homepage` equal to `repository` gives the `redundant` warning. So the new value does not trigger the lint.
- Gates: `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0, 210 + 11 pass, 0 fail.
- Contract notes: the contract has no `Contract notes:` IDs; the handoff says `None`.
- Mutants: none. Every point is configuration and is checked by a command or a probe.

## Not verified

- Contract point 2, crates.io shows the new link after the next publish: needs a real publish by a person. Confirm by opening the `blt` page on crates.io after the next release.
