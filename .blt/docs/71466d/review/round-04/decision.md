# Decision: B39, round 04

## Verdict

accepted

## Changes

None.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 | The full test gate failure comes from unrelated archive wording added to `crew/README.md` and the existing `tests/cli.rs` expectation. It is outside B39's contract. Track and fix it separately. The B39-specific behavior and mutant checks pass in a temporary copy with that unrelated wording restored. |

## Decided by the person

The person asked to continue without selecting a different scope option. The lead used the reported recommendation to keep the unrelated gate failure outside B39.

## Sources

- `blt show B39`
- `.blt/docs/71466d/review/round-04/handoff.md`
- `.blt/docs/71466d/review/round-03/decision.md`
- `.blt/docs/71466d/review/round-04/audit-lead.md`
- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo +1.89 test --locked`
- Temporary mutant runs for all six contract points
