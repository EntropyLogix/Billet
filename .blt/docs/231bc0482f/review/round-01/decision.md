# Decision: B265, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Test the written summer offset

- Change: add tests of the offset in winter and in summer for `Australia/Lord_Howe` (10:30 and 11:00) and `Antarctica/Troll` (0:00 and 2:00), read through `builtin_zone`. No product code change is needed. Source: lead-1, case a.
- Where: `src/loop/usage.rs`, tests
- Done when: the tests pass, and they fail in a copy where `parse_posix_tz` uses standard time plus 1 hour in place of the written summer offset.

### D2 (P3) Correct the 2036 time in the handoff

- Change: in the round 02 handoff, repeat the release, the method and the zones that do not fit one rule, and give the 2036 Gaza change as 2036-10-17 23:00 UTC. Source: lead-2.
- Where: round 02 `handoff.md`, Summary
- Done when: the text agrees with the 2026e data.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1, case b: a test for the exact rule of every zone | It would be a second copy of the table. The contract asks for a test that reads every rule and for reset times of eight named zones; both exist. The audit compared all 598 rules with IANA 2026e. |

## Decided by the person

None. No contract point changes.

## Sources

- `audit-lead.md` (the only report of this round)
