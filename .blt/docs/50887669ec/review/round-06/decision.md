# Decision: B129, round 06

## Verdict

changes needed

## Changes

Round 05 D1-D4 pass their checks. Two findings remain in stage 1. By Q3 the next round fixes stage 1 only. Do not commit the stage or start stage 2. Report used: `audit-lead.md` of round 06 (the only report).

### D1 (P1) Use the right Git for the fingerprint (lead-1)

- Change: Keep the initial Git lookup in the caller's folder. For the fingerprint work after that, honor relative `PATH` entries from the repo top, as 1.5.0 does. Keep unset, empty and absolute `PATH` behavior.
- Where: `src/loop/fingerprint.rs:50-73`, `src/loop/main.rs:63-75`.
- Done when: A golden recorded from `v1.5.0` runs `fingerprint` from a nested folder with different `git` entries at the two relative paths. It proves that the port uses Git from the repo top for the fingerprint. The two paths must give different results if the port keeps the first lookup. Both replays pass, and the unset and missing `PATH` tests still pass.

### D2 (P2) Put E2 and E6 in the goldens (lead-2)

- Change: Add golden cases for `flow` with no README and for the built-in skill version when `VERSION` says something else. Follow G2-G4 for recorded and written results.
- Where: `tests/golden/loop/flow`, `tests/golden/loop/usage`, and the golden replay if needed.
- Done when: The goldens check the exact output, exit code and files for both exceptions. The port prints the loop text without a README and uses its build version in the warning. The handoff lists the reason for each written result.

Run the README gates, the CI registry check and the Windows compile check. Keep the other stage 1 goldens and behavior.

## Rejected points

| Point | Reason |
| --- | --- |
| Reopen round 05 D1-D4 | The named checks passed. The relative `PATH` case is a new finding. |
| B105, B138, B115, B147 not done | The handoff gives their later stages. |

## Decided by the person

No new contract or scope decision. No contract point changed.

## Sources

- `blt show B129`; `architecture.md` A3, A5, G1-G5, E2, E6 and stage 1; `contract-audit.md`; round 05 `decision.md`; round 06 `handoff.md` and `audit-lead.md`.
