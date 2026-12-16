# Decision: B159, round 09

## Verdict

changes needed

## Changes

### D1 (P1) Keep foreign files that appear during chapter removal

- Finding: `lead-3` accepted.
- Where: `src/loop/navigate/edits.rs`, chapter removal batch, and
  navigator CLI tests.
- Change: Stage only paths checked as notes for that removal.
  Do not treat a new path seen after the check as a notes file.
- Done when: A probe or test adds a plain `foreign.md` while remove
  reads a known topic, after the first listing. Its bytes stay the
  same. If removal succeeds, only the checked notes are gone and
  only those notes get removal rows. If it refuses, all old notes
  stay and it gives no success text. Keep the existing rollback
  and recovery tests.

### D2 (P2) State one Git rule for remove in the guide

- Finding: `lead-4` accepted.
- Where: `loop/README.md`, `## Navigator`.
- Change: Remove the claim that `remove` runs without Git and
  exclude `remove` from the general `Not committed:` rule. Keep
  the text about shared lookup, no commit or index check after it,
  and the fixed last line.
- Done when: Both parts of the guide agree on what `remove`
  does. Run the README gates with the other changes.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 08 D1-D5 | The 2026-12-16 contract removed the Git file reader. These items do not apply to shared lookup. |
| `lead-1`, `lead-2` | Person (navigator, night mode, 2026-12-16): these are faults of the shared lookup `issue::locate` that all navigator and loop commands had before B159. B159 only uses that lookup. Moved to proposal B168 (find the project through `blt`). Do not change `issue::locate` in B159. |

## Decided by the person

`lead-1` and `lead-2` are out of scope for B159 and moved to B168
(see Rejected points). Do only D1 and D2 above. Keep shared lookup
as it is, no direct Git file reads, and no commit check, Git index
change or `Not committed:` line for `remove`.

## Sources

- Round 09 `audit-lead.md`: only report, `lead-1` to `lead-4`.
- Round 09 `handoff.md`, round 08 `decision.md`, B159, `design.md`
  and `architecture.md`. Round 02 D1 and round 03 D1 give the earlier
  lookup cases.
