# Decision: B162, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Keep the CI registry check green

- Change: Accept lead-1. Use the new rule in the tracked `.blt/.gitattributes`. Keep the old rule diagnostic for other registries.
- Where: `.blt/.gitattributes`, CI step `cargo run --locked -- check`.
- Done when: The CI step exits 0 on the tracked registry in a fresh checkout, without a repair step.

### D2 (P1) Replace the old rule in place even when the new rule is present

- Change: Accept lead-2. Replace each exact old rule in place, even if the new rule is already present. Keep all other lines. Align `SPEC.md` and the mixed-rule test with this behavior.
- Where: `src/store.rs`, `SPEC.md`, `tests/cli.rs`.
- Done when: A test puts `*.jpg text` between the new rule and the old rule, runs `blt init`, and checks the file has the new rule at both positions with `*.jpg text` still between them. A JPG with NUL and CR LF bytes then stays the same in the Git blob and after checkout. The README gates pass on Linux and Windows for the new handoff.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both findings need changes. |

## Decided by the person

No contract or scope change. The advice is to keep the rule, in-place change, binary and text checks, help and docs, and Linux and Windows gates. No answer was given in this round.

## Sources

- B162 contract and round 03 handoff.
- Round 02 decision D1, met by the recorded Windows runs, including Rust 1.89.
- Round 03 lead report, Linux gates, and probes. No other auditor reports.
