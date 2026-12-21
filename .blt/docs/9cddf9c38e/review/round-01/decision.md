# Decision: B240, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Verify the macOS failure mode

- Change: Accept `lead-1`. Keep the test-only shutdown fix and provide platform evidence for the contract's billet-mac requirement. The handoff must record a full `cargo test --locked` result on billet-mac and a control showing that the inherited-peer setup without the shutdown call fails in the macOS failure scenario.
- Where: `tests/cli.rs:23521-23534` and the B240 handoff evidence.
- Done when: The fixed test passes in the full billet-mac suite, the control without `shutdown(Shutdown::Write)` fails for the inherited-peer case, Linux gates remain passing, and the handoff records the results.

## Rejected points

| Point | Reason |
| --- | --- |
| No production-code change | `finish_cruise_end` writes and flushes output before the offset, and the Linux regression and full suite pass. The evidence supports a test setup fault. |
| No assertion-text change beyond `{:?}` | This only makes non-printing stderr bytes visible and is covered by reading the assertion. |

## Decided by the person

None. No contract or scope change.

## Sources

- B240 contract from `blt show B240`.
- Round 01 `handoff.md`.
- Lead audit in `audit-lead.md`. No other auditor reports.
