# Decision: B39, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Test contract-audit reruns

- Change: Extend the CLI review-loop test to modify an existing `contract-audit.md`, run `blt-crew audit ID` again, and verify that the report is replaced by the current template.
- Where: `tests/cli.rs` near the existing proposal audit assertions.
- Done when: The test fails if the existing-report render at `crew/bin/crew:734` is removed.

### D2 (P2) Test the contract-auditor checklist

- Change: Assert that the generated contract-auditor instructions contain every required check from contract point 2, including conflicts, missing references, unverifiable criteria, missing cases, ambiguous rules, and out-of-scope work.
- Where: `tests/cli.rs` in `crew_review_loop`.
- Done when: The test fails when any required check is removed or changed in `crew/roles/contract-audit.md`.

### D3 (P2) Test the contract-audit template

- Change: Assert the generated report template contains both verdict choices and the CA finding heading with priority, location, problem, reproduction, and expected-result fields.
- Where: `tests/cli.rs` near the first `contract-audit.md` assertion.
- Done when: The test fails when any required template field is removed or renamed in `crew/templates/contract-audit.md`.

### D4 (P2) Test report visibility to proposal roles

- Change: After creating the contract audit, invoke the architect or designer and assert that its `Read:` list includes `contract-audit.md`.
- Where: `tests/cli.rs` after the proposal audit setup, covering `crew/bin/crew:397-400`.
- Done when: The test fails if the contract-audit document is removed from proposal-role lineage.

### D5 (P1) Restore the format gate

- Change: Apply the repository formatter to the changed test code and keep the tree formatted.
- Where: `tests/cli.rs:9257-9261` and any other files reported by `cargo fmt -- --check`.
- Done when: `cargo fmt -- --check` exits 0.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No points were rejected. |

## Decided by the person

None requested. The five changes stay within the approved contract and restore the required gate.

## Sources

- B39 contract in `blt show B39`.
- `.blt/docs/71466d/review/round-02/handoff.md`.
- `.blt/docs/71466d/review/round-02/audit-lead.md`.
