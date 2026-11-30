# Audit: B18, round 03 (lead)

## Verdict

changes needed

## Code state

`blt-crew` reports `Code: WARNING: CHANGED since the handoff` for the main
checkout. The handoff fingerprint is `HEAD e17d887043eba2bdb196cc7477d652f197679d90 diff 5d50fb424254 untracked e69de29bb2d1`; the current main checkout is `HEAD 9be67d3956af9baba3d8f9e6e26366ab946950f2 diff ebb7b678883d untracked e69de29bb2d1`. The B18 implementation is in `../Billet-b18` at the handoff HEAD with the submitted changes, so I audited that worktree as the handoff directs.

## Findings

### lead-1 (P2) Added code comments violate the repository instructions

- Where: `../Billet-b18/src/commands.rs:640-641` and `../Billet-b18/tests/cli.rs:5476-5479`.
- Problem: the submitted implementation adds Rust doc comments. The repository instructions require no comments in code except for an external constraint that code cannot express.
- Reproduce: `git -C ../Billet-b18 diff -- src/commands.rs tests/cli.rs | rg '^\\+\\s*(///|//)'` prints the added comments.
- Expected: remove the added comments from the implementation and tests while keeping the behavior and tests intact.

## Verified claims

- The full gates pass in `../Billet-b18`: `cargo fmt -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` all exited 0. The suite ran 11 unit tests, 45 CLI tests, and zero doctests.
- `cargo test --locked --test cli every_command_contract -- --nocapture` passes. Its page checks at `tests/cli.rs:5484-5570` cover `help CMD`, `CMD --help`, `CMD -h`, `-h` among arguments, synopsis placeholders, option descriptions, examples, and the 80-column limit.
- The general-help checks at `tests/cli.rs:5806-5861` cover the shared placeholders, every command page, continuation indentation, description spacing, and the `blt help CMD` pointer. The two placeholder mutants from the handoff both fail this test: changing `PRIORITY` to `N` fails at line 5812, and changing `STATUS` to `S` fails at line 5813.
- The two general-help layout mutants from the handoff both fail `every_command_contract`: changing the continuation indent to two spaces fails at line 5848, and allowing the tight description column at a 34-character synopsis fails at line 5839.
- The unwrapped usage-hint mutant fails `every_command_contract` at the exact expected wrapped stderr strings. The independent checks at `tests/cli.rs:5406-5431` also reconstruct each emitted synopsis and enforce the 80-column limit.
- The command implementation at `src/commands.rs:1335-1443` uses the same `wrap_synopsis` layout for command pages and usage hints. `src/commands.rs:1220-1236` derives option placeholders from each command synopsis, and `src/commands.rs:1251-1333` supplies descriptions, command-specific sentences, and examples for every command.
- `blt help UNKNOWN` and `blt help CMD EXTRA` are covered by `tests/cli.rs:5866-5879` and return exit 2 with stderr only. The approve and revise sentences are asserted at `tests/cli.rs:5889-5897`.
- The full command contract still covers the previous round's page, dispatch, usage-error, placeholder, and MCP behavior. No functional regression was reproduced.

## Not verified

- None.
