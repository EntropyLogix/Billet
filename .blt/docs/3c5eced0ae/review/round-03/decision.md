# Decision: B198, round 03

## Verdict

changes needed

## Changes

### D1 (P2) State which wait comes first (lead-1)

- Change: In all three texts, say that when no entry can start, cruise waits for a busy agent outside peak hours before it waits for a peak to end. Keep the free-place, `no agent left`, `--allow-peak` and running-role rules.
- Where: `loop/roles/config.md:64-69`, `loop/roles/navigator.md:184-190`, `loop/README.md:786-793`.
- Done when: All three texts match the probe: with Claude outside peak hours but busy, and Codex in peak hours, cruise prints `waits for agent claude`. The peak wait, free-place and all-limited tests still pass.

### D2 (P2) Name one engine for the cruise run (lead-2)

- Change: Say that one background engine runs all issues in the cruise run, not that each issue gets its own engine. Keep the same roles and issue limit.
- Where: `loop/roles/navigator.md:152-154`.
- Done when: The role agrees with `src/loop/text.rs:76-81` and the two-issue probe, which shows one shared driver. Update only expected text in tests that check the prompt.

## Rejected points

| Point | Reason |
| --- | --- |
| Change cruise agent choice or engine setup | The probe shows the code works. The texts give the wrong rule. |
| Reopen round 02 D1 or D3 | The skill now separates the list, and the navigator gives a way to go on without `load N`. |

## Decided by the person

None. No contract change. Keep the changes to text and matching test text.

## Sources

- `blt show B198`, the round 03 handoff and the round 02 decision.
- Round 03 `audit-lead.md`: lead-1 and lead-2 need changes. No other auditor report was listed.
