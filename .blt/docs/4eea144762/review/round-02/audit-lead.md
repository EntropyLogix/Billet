# Lead audit

## Result

Changes needed. The worktree fingerprint matches the handoff. The implementation passed the focused checks, but the previous Windows gate decision is incomplete.

## Findings

### lead-1

- Priority: P2
- Kind: normal use
- Place: `.github/workflows/ci.yml:24-26`, previous decision D1
- Problem: The handoff treats the Windows CI matrix as proof of all README Development gates, but the matrix does not run `cargo +1.89 test --locked` on Windows. The previous decision explicitly requires that Windows gate or equivalent evidence.
- Reproduce: Read `.github/workflows/ci.yml`. Its Windows matrix runs `cargo fmt --check`, clippy, and `cargo test --locked`, with no Rust 1.89 toolchain test.
- Expected: Add equivalent Windows Rust 1.89 test evidence to the CI or record a successful Windows `cargo +1.89 test --locked` run in a later handoff.

## Verified claims

- Code state: the handoff fingerprint matches `blt-loop status B162`.
- New `.gitattributes` rule and binary behavior: checked by `gitattributes_preserves_binary_docs_and_normalizes_text`; it passed. A temporary mutant that made `blt init` write `* text eol=lf` failed this test at `tests/cli.rs:446`.
- Legacy replacement and preservation: checked by `gitattributes_update_and_matching_rules` and `crlf_and_gitattributes_are_reported_and_repaired`; both passed.
- `blt check` diagnostics for the new, old, missing, and duplicate rules: checked by `crlf_and_gitattributes_are_reported_and_repaired`; it passed.
- Help, `SPEC.md`, and `README.md`: checked by assertions in `crlf_and_gitattributes_are_reported_and_repaired`; it passed.
- Previous decision D1: the CI matrix in `.github/workflows/ci.yml` runs format, clippy, tests, and `blt check` on `windows-latest`, but it does not run the required Windows Rust 1.89 test. This is lead-1.
- Linux gates: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked -q`, `cargo +1.89 test --locked -q`, and `cargo package --locked --allow-dirty -q` all passed.
- No Contract notes were present in the handoff.
- No other auditor report was available. The status showed only this lead report in progress.

## Contract and scope advice

- Keep `* text=auto eol=lf` as the required rule. The implementation and tests pass.
- Keep exact replacement of the old rule while preserving other lines. The implementation and tests pass.
- Keep binary round-trip coverage under `.blt/docs/`. The focused test passes and catches the mutant.
- Add Windows Rust 1.89 test evidence to complete D1. The current workflow covers the other required commands.

Person answers: none in this round.

## Mutants

- Binary rule behavior: the mutant was caught by `gitattributes_preserves_binary_docs_and_normalizes_text`.
- No mutants were made for documentation or diagnostic text points. They do not change product behavior.

## Not verified

The Windows Rust 1.89 runtime gate remains unverified.

## Reports used

No other auditor report was available.
