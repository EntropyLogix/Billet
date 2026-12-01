# Decision: B38, round 03

## Verdict

changes needed

## Changes

### D1 (P2) Protect the developer contract-note author

- Change: Make the developer prompt test distinguish the contract-change note from the architect or designer handoff note and assert `blt note {{ID}} --by dev` on the note that contains `contract changed with the person's approval`.
- Where: `tests/cli.rs:7532-7548`.
- Done when: A temporary mutant that removes `--by dev` only from `crew/roles/dev.md:17` fails `cargo test crew_review_loop -- --exact`, while the unchanged prompt passes.

### D2 (P1) Restore the review-loop test gate

- Change: Align the proposal contract-audit wording in `tests/cli.rs` and `crew/README.md` so the documented flow and its assertion agree.
- Where: `tests/cli.rs:7294-7298` and `crew/README.md:33`.
- Done when: `cargo test crew_review_loop -- --exact` passes and `cargo test --all-targets --all-features` passes.

## Rejected points

| Point | Reason |
| --- | --- |

None.

## Decided by the person

No contract or scope point was presented to the person. Both changes keep the approved B38 scope for crew role text, README text, and regression tests.

## Sources

- B38 contract from `blt show B38`.
- `.blt/docs/359ab8/review/round-03/handoff.md`.
- `.blt/docs/359ab8/review/round-02/decision.md` and `.blt/docs/359ab8/review/round-02/audit-lead.md`.
- `crew/roles/dev.md:14-23`, `crew/roles/lead.md:5-25`, `crew/README.md:192-203`, and `tests/cli.rs:7294-7298,7532-7548,7757-7779`.
- `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test crew_review_loop -- --exact`, and `cargo test --all-targets --all-features`.
