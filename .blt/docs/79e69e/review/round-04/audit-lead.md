# Audit: B18, round 04 (lead)

## Verdict

changes needed

## Code state

`blt-crew` reports `Code: matches the handoff` for `HEAD 575263d48ba0d1085bb15ada5d272c81790498ac diff 0a72bebdf545 untracked e69de29bb2d1`.
The B18 handoffs identify the implementation worktree as `../Billet-b18`, so the implementation and its submitted tests were audited there.

## Findings

### lead-1 (P3) Added code comments still violate the repository instructions

- Where: `../Billet-b18/src/commands.rs:640-641` and `../Billet-b18/tests/cli.rs:5466-5467` and `../Billet-b18/tests/cli.rs:5476-5479`.
- Problem: the submitted B18 diff still adds Rust doc comments, while `AGENTS.md` requires no comments in code except for an external constraint that code cannot express. This also contradicts the round-04 handoff claim that the added comments are absent.
- Reproduce: `git -C ../Billet-b18 diff -- src/commands.rs tests/cli.rs | rg '^\\+\\s*(///|//)'` prints the three added doc-comment blocks.
- Expected: remove the added comments from the implementation and tests while keeping the behavior and assertions unchanged.

## Verified claims

- `cargo fmt -- --check` passed in `../Billet-b18`.
- `cargo clippy --locked --all-targets -- -D warnings` passed in `../Billet-b18`.
- `cargo test --locked` passed in `../Billet-b18`: 11 unit tests, 45 CLI tests, and doc-tests completed successfully.
- `cargo test --locked --test cli every_command_contract -- --nocapture` passed. It covers every listed command page, the three help forms, option descriptions, examples, self-describing placeholders, general-help layout, usage hints, unknown help commands, extra help arguments, and both approve/revise subtask sentences.
- Manual probes confirmed `blt help update`, `blt update` usage hints, `blt help UNKNOWN`, `blt help update extra junk`, and the compact general help output. The usage lines stayed within 80 columns.
- The text-value mutant replacing `asks_for_help` with a match on any `--help` or `-h` argument was killed by `every_text_argument_by_kind`, preserving text values and MCP behavior.
- The following product mutants were each applied in a temporary copy and killed by the named tests: help dispatch disabled, usage wrapping removed, general and per-command placeholders changed to `N`, a command example fallback introduced, an option description removed, approve detail removed, revise detail removed, general synopsis wrapping disabled, unknown-help wording changed, the general-help pointer removed, MCP help enabled, and the extra-argument hint changed. `every_command_contract`, `every_text_argument_by_kind`, or `mcp_cli_parity_all_tools` failed for each mutant.
- No functional regression or unverified contract point was reproduced.

## Not verified

None.
