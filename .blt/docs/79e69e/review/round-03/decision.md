# Decision: B18, round 03

## Verdict

changes needed

## Changes

### D1 (P2) Remove added code comments

- Change: remove the Rust doc comments added by the B18 implementation and its tests. Keep the implementation and assertions unchanged.
- Where: `src/commands.rs:640-641` and `tests/cli.rs:5476-5479` in `/config/workspace/Billet-b18`.
- Done when: `git diff -- src/commands.rs tests/cli.rs | rg '^\\+\\s*(///|//)'` prints no added comments, `cargo fmt -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` pass, and `cargo test --locked --test cli every_command_contract -- --nocapture` still passes.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No other reproduced finding requires a change. |

## Decided by the person

None. The finding is a repository-instruction violation, so no contract decision is required.

## Sources

- `.blt/docs/79e69e/review/round-03/audit-lead.md`.
- `blt show B18`.
- Repository instructions in `AGENTS.md` requiring no comments in code except for an external constraint.
