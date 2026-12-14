# Decision: B162, round 05

## Verdict

changes needed

## Changes

### D1 (P3) Name the missing rule in the README

- Change: Accept lead-1. Say that `blt check` reports a missing `* text=auto eol=lf` rule or a present old `* text eol=lf` rule. Keep the `blt init` repair and the note about LF and binary files.
- Where: `README.md:434-436`.
- Done when: The README matches `src/check.rs:755-772`. A fresh file with only the new rule passes `blt check`. A file with neither rule reports the new rule as missing. No code or contract change is needed.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The lead report has one finding, and D1 covers it. |

## Decided by the person

No new decision on scope or contract. Keep the new rule, LF for text, the binary round trip, exact in-place repair, the `check` hint, the rule in help and both docs, and the Linux and Windows gates.

## Sources

- B162 contract, round 05 handoff, and round 04 decision.
- Round 05 lead report, local probes, Linux gates, and the checked Windows gate proof. No other auditor reports.
