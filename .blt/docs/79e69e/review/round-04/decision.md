# Decision: B18, round 04

## Verdict

changes needed

## Changes

### D1 (P3) Remove added code comments

- Change: remove the added Rust doc comments from the B18 implementation and its tests. Keep the implementation and assertions unchanged.
- Where: `../Billet-b18/src/commands.rs:640-641` and `../Billet-b18/tests/cli.rs:5466-5467` and `../Billet-b18/tests/cli.rs:5476-5479`.
- Done when: `git -C ../Billet-b18 diff -- src/commands.rs tests/cli.rs | rg '^\\+\\s*(///|//)'` prints no added comments, `cargo fmt -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` pass in `../Billet-b18`, and `cargo test --locked --test cli every_command_contract -- --nocapture` still passes.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No other reproduced finding requires a change. |

## Decided by the person

None.

## Sources

- `.blt/docs/79e69e/review/round-04/audit-lead.md`.
- `.blt/docs/79e69e/review/round-03/decision.md`.
- `blt show B18`.
- Repository instructions in `AGENTS.md` requiring no comments in code except for an external constraint.
