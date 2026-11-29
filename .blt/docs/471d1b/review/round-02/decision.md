# Decision: B16, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Protect the Antigravity command in the crew README

- Change: Add an assertion to the CLI documentation test that `crew/README.md` names Antigravity (`agy`) and shows `/blt-crew dev ID` as its explicit invocation. Keep the existing documentation line.
- Where: `tests/cli.rs` and `crew/README.md`
- Done when: A temporary mutant removing the line “In Antigravity (`agy`), start a role with `/blt-crew dev ID`.” from `crew/README.md` makes the targeted test fail, and the current tree passes the targeted test and the full test suite.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No additional auditor points were available. |

## Decided by the person

None.

## Sources

- `blt show B16`
- `.blt/docs/471d1b/review/round-02/handoff.md`
- `.blt/docs/471d1b/review/round-01/decision.md`
- `.blt/docs/471d1b/review/round-02/audit-lead.md`
- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked`
- `agy -p '/blt-crew status B1'` and `agy -p '/blt-crew dev B1'` in a temporary project
