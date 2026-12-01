# Decision: B38, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Shorten the role prompts

- Change: remove repeated wording from the developer and lead prompts. Keep the approval gate, the list of changed points, the required note, the architect or designer handoff, and the `Next:` behavior. Keep the full explanation in `crew/README.md` where it helps readers.
- Where: `crew/roles/dev.md` and `crew/roles/lead.md`.
- Done when: the prompts are shorter than the current versions, use simple Basic English, and still state every rule in the contract. Update `tests/cli.rs` to check the shorter text and keep the existing status-flow checks. Run `cargo fmt`, `cargo clippy -D warnings`, and the full test suite.

## Rejected points

| Point | Reason |
| --- | --- |
| B40 audit refusal wording | Separate issue B40. It is outside B38. |

## Decided by the person

The person requires agent prompts to use as few tokens as possible while staying clear and exact.

## Sources

- B38 contract in `blt show B38`.
- `crew/roles/dev.md`, `crew/roles/lead.md`, `crew/README.md`.
- `tests/cli.rs:7827-7959`.
- `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, and `cargo test --all-targets --all-features`.
