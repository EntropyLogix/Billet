# Decision: B158, round 03

## Verdict

changes needed

## Changes

### D1 (P2) Keep contract note evidence in a later acceptance

- Change: When `accept` makes the next handoff, keep or point to the last handoff's contract note evidence. Do not mark a missing note done. The lead checks whether the listed change affects the old evidence; the verdict rules stay the same.
- Where: `src/loop/accept.rs:109-134,445-457`, `loop/roles/lead.md:3-10`.
- Done when: Add a P3 contract note and its proof to an accepted handoff. Save the tree, change one file that does not affect the proof, and run `accept` without `--no-audit`. The lead has the note and proof and is not told to report it as missing. Test that a note with no proof stays open.

## Rejected points

| Point | Reason |
| --- | --- |
| `lead-1` (symlink target change not seen by close) | Person (navigator, night mode, 2026-12-16): the fingerprint does not count the target of untracked symlinks. This is older than B158 and affects every round, not only `accept`. Moved to proposal B169. Do not add tree checks for it in B158. |

## Decided by the person

`lead-1` is out of scope for B158 and moved to B169 (see Rejected points).
Do only D1 above. Keep B and the round 01 `lead-8` choice.

## Sources

- `blt show B158` (contract, hash `fe1e0706a87da9fc`).
- Round 03 `handoff.md` and `audit-lead.md`; round 02 `decision.md`.
- `status` showed only the round 03 lead report. D1 takes `lead-1`; D2 takes `lead-2`.
