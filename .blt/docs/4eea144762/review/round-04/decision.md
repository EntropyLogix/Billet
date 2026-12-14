# Decision: B162, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Keep bytes that Git reads

- Change: Accept lead-1. Find and replace the exact old rule even when another line in `.blt/.gitattributes` is not UTF-8. Keep all other bytes. Report the old rule with the `blt init` hint.
- Where: `src/store.rs`, `src/check.rs`, and the CLI tests.
- Done when: A test writes `b"# caf\xe9\n* text eol=lf\n*.png -text\n"` to `.blt/.gitattributes`. Before repair, `check` reports the old rule and the `blt init` hint. After `init`, the file is `b"# caf\xe9\n* text=auto eol=lf\n*.png -text\n"` and `check` exits 0.

### D2 (P2) Make the Windows gates verifiable

- Change: Accept lead-2. Run all four README gates on native Windows for the next handoff and leave proof that the auditor can check. The round 04 claim is not a confirmed failure or a confirmed pass.
- Where: README development gates and the next handoff.
- Done when: All four commands exit 0. The handoff gives the Windows toolchains, commands, exit codes, and the paths and hashes needed to match the tested files and read the gate results. Keep the Linux gates and the fresh checkout registry check passing.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both findings need work. |

## Decided by the person

No contract or scope change. Keep the new rule and LF for text, exact repair and the `check` hint, the rule in help and both docs, the binary round trip, and gates on Linux and Windows. No answer was given in this round.

## Sources

- B162 contract, round 04 handoff, and round 03 decision.
- Round 04 lead report, Linux gates, and probes. No other auditor reports.
