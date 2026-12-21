# Decision: B237, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Make the concurrent state-write regression deterministic (lead-1)

- Change: strengthen the concurrent state-write test so it reliably exercises writers contending on the fixed temporary state paths and fails when the Unix per-directory lock is removed.
- Where: `tests/cli.rs`, with the synchronization code in `src/loop/session_state.rs` kept as submitted.
- Done when: the test passes with the submitted code, fails with the lock-removal mutant from lead-1, and still passes the three macOS runs required by the issue.

## Rejected points

| Point | Reason |
| --- | --- |
| No other product or scope issue | The target tests, failure-injection tests, full suite, format gate, clippy gates, Windows-target clippy, Rust 1.89 suite, and diff check passed. |

## Decided by the person

No contract or scope point needs a decision. D1 is within the existing contract requirement to fix the macOS state-write failure.

## Sources

- `blt show B237`
- `handoff.md`, round 01
- `audit-lead.md`, round 01 (lead-1)
- No other auditor reports were finished when the audit was written.
