# Decision: B249, round 06

## Verdict

changes needed

## Changes

### D1 (P1) Keep the date of a Claude reset at session end

- Change: Keep the stated day for the Warsaw `C1` reset when the worker saves the session end at the reset. Do not block the entry into the next day (`lead-1`).
- Where: `src/loop/usage.rs:608-630` and the Claude reset tests.
- Done when: `resets 10:10am (Europe/Warsaw)` with `ended=2026-12-20T09:10:00Z` saves `1797757800`, not `1797844200`, and the expired mark does not block Claude. Test this in the engine. Keep the normal future clock, the true overnight reset, and the limit on named-zone support.

### D2 (P2) List and test the local AGY third-party quota

- Change: Add the `Third-party quota reached` form to the B249 catalog. Give its B247 session 19 log path, its final error result shape, and its `Resets in <Nh><Nm><Ns>` field (`lead-2`). The engine already handles the form.
- Where: The issue's message catalog and `loop_cruise_handles_agy_usage_limit_catalog` in `tests/cli.rs:15166`.
- Done when: A test replays the final error with exit 3 and `Resets in 160h47m1s. (response may be truncated)`. At `2026-12-22T04:54:36Z` it saves `1798494097` and starts the next entry. The catalog links `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/19/log`. All catalog cases and the full suite pass.

## Rejected points

| Point | Reason |
| --- | --- |
| New forms without a local source, other date formats, and other named zones | No need to widen B249. Keep these in `B253` under the agreed scope. |

## Decided by the person

No new question or contract change. The scope agreed with Adam still applies. D1 enforces the stated reset time for `C1`; D2 enforces the list and test for each local form. The four round 05 changes passed their checks.

## Sources

- `blt show B249` and `blt show B253`.
- Round 05 `decision.md` (D1-D4), round 05 `handoff.md` (catalog), and round 06 `handoff.md`.
- Round 06 `audit-lead.md`; both lead findings used. `blt-loop status B249 06` showed no other audit report.
