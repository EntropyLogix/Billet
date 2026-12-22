# Decision: B264, round 03

## Verdict

accepted

## Changes

None. D1, D2 and D3 of round 02 are done: each listed mutant is caught by
a named test, or the check is gone (`audit-lead.md`, "Previous decision").
Every behavior point of the contract has a mutant that a test catches,
except A8 (lead-1, P4).

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 (P4): `Setup::Retry` of `recover_loop` in `load_nav` (`src/loop/navigate.rs:2611-2613`) repeats the check after the read | It does no harm and gives the same result as the tested check at `navigate.rs:2615`. Navigator note of round 03: a guard with no test that does no harm is P4, not a new round. |
| Native macOS and Windows runs of round 03 | Not a change for the developer: no macOS or Windows machine here. Round 01 passed natively; Adam or the navigator runs `billet-mac` and `billet-win` before the merge (navigator notes). |
| Windows delete-pending directory may give `PermissionDenied` in `directory_id` | Not verified (rare system); a native Windows test would confirm. Outside what can be checked here. |
| Rebase on the new `main` (release 1.5.6) | Not part of this round; it happens at integration. Navigator note: not merged before the release, and Adam decides before close. |

## Decided by the person

No person in this session. No contract point is changed and no question is
open.

## Sources

- `.blt/docs/14feb41038/review/round-03/audit-lead.md` (lead; the only report
  in this round, finished).
