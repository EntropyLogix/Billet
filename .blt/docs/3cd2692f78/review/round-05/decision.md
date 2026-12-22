# Decision: B249, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Keep the date of a Devin reset at session end

- Change: Keep the stated UTC clock for `D1`. Use the short wait to tell a true midnight rollover from a reset reached when the session ends (`lead-1`).
- Where: `src/loop/usage.rs:185-248` and Devin reset tests.
- Done when: A one-second notice for `14:21 UTC` with `ended=2026-12-20T14:21:00Z` saves `1797776460`, not `1797862860`. A short wait to `00:01 UTC` just before midnight still uses the next day. The nine source logs keep their current deadlines.

### D2 (P1) Keep a zero OpenCode wait distinct from a missing wait

- Change: Read the stated `retryAfterMs: 0` as a reset at the time of the report (`lead-2`).
- Where: `src/loop/usage.rs:780-787,912-925` and the `O1` CLI test.
- Done when: At `2026-12-20T14:05:00Z` a zero wait saves `1797775500` and does not block the entry for the round. No field still gives `=1`, and a positive wait still rounds up.

### D3 (P1) Keep a negative quota flag on the failure path

- Change: Do not treat a quota flag as an affirmative limit because a colon follows the limit words (`lead-3`).
- Where: `src/loop/usage.rs:1083-1101` and the plain failure tests.
- Done when: The Codex `turn.failed` case `Quota exceeded: false; startup failed: permission denied.` ends as `failed`, with no usage mark or next entry. The current catalog tests still pass.

### D4 (P2) Limit new named clock support to the catalog

- Change: Apply the agreed scope: keep the new named clock reset for Warsaw, and leave other named zones to `B253` (`lead-4`). Keep the old UTC and limit behavior.
- Where: `src/loop/usage.rs:592-615,724-746` and the named clock tests.
- Done when: `C1` still gives the catalog deadlines with and without system zone files. The Toronto probe gives no reset in both cases. The documented forms and full suite still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| New forms, date formats, and named zones outside this catalog | They belong to `B253`; no wider support is needed for B249. |

## Decided by the person

No new question or contract change. The scope agreed with Adam still applies. D1 and D2 enforce the stated reset, D3 enforces plain failure, and D4 enforces scope.

## Sources

- `blt show B249`, `blt show B253`, and round 04 `decision.md`
- Round 05 `handoff.md` and `audit-lead.md` (`lead-1` to `lead-4`, all used)
- `blt-loop status B249`: no other round 05 audit report
