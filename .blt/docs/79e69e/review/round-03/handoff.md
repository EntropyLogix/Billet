# Handoff: B18, round 03

## Summary

Implemented D1-D3 from the round-02 decision in the B18 linked worktree.

## Changes

- D1: kept the general help option values self-describing and added global checks for every single-letter placeholder, including the Options block.
- D2: indented wrapped synopsis continuations by four spaces and moved descriptions to a separate column when two separating spaces would not fit.
- D3: wrapped usage-error synopses with the same `wrap_synopsis` layout used by command pages.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:5812-5823` asserts the general Options labels and rejects every single-letter placeholder. `cargo test --locked --test cli every_command_contract -- --nocapture` passed. |
| D2 | `src/commands.rs:1407-1417` applies the deeper continuation indent and two-column threshold. `tests/cli.rs:5806-5861` checks line width, continuation indentation, and description spacing. The targeted contract test passed. |
| D3 | `src/commands.rs:1430-1443` wraps usage hints with `wrap_synopsis`. `tests/cli.rs:5406-5431` checks every emitted usage hint for the 80-column limit and its reconstructed synopsis. The targeted contract test passed. |

## Checks run

- `cargo fmt -- --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked` passed, 45 CLI tests and all other tests passed.
- `cargo run --quiet -- update 2>&1 >/dev/null | awk '{ print length, $0 }'` produced usage lines of 23, 66, 48, and 22 columns.

## Disputed

None.

## Unrelated problems recorded

None.

Fingerprint: HEAD e17d887043eba2bdb196cc7477d652f197679d90 diff 5d50fb424254 untracked e69de29bb2d1
