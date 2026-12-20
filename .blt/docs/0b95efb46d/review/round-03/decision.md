# Decision: B228, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Take the end of the run the reader saw (lead-1)

- Change: Tie the end claim to the run the reader saw. Under the claim lock, refuse the claim if that run is gone or has been replaced, even if the new run also has an end. Use the same rule for `navigate cruise` and `session wait`.
- Where: `src/loop/engine.rs:82-107,1771-1777,1789-1795`; `src/loop/cruise.rs:327-334,351-359,428-448`.
- Done when: Hold an old reader before its claim, read the old end from another call, then start and stop a new cruise. On resume, neither kind of old reader can print or remove the new end. A new `navigate cruise` still reads and signals it once.

### D2 (P1) Keep the end readable if its reader fails (lead-2)

- Change: Keep an end available to a later call if the first reader fails or exits before printing it. An incomplete claim must not look like a live claim forever. Keep one reader per end and keep a new run separate.
- Where: `src/loop/engine.rs:96-121,1771-1777`; `src/loop/cruise.rs:433-455,586-593`.
- Done when: Block the final offset write, remove the fault, then retry; also kill the reader while it waits for `events.guard` after the claim and retry. Each retry reports the unfinished end and gives one end bell. A second reader of an end already being read still gives no extra end bell.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both lead findings need a change to finish round 02 D1. Round 02 D2 passes. |

## Decided by the person

No new decision is needed. Keep point 1 and finish the one-reader end check from round 02 D1. Keep the setting and default in point 2, wrong-value handling in point 3, and the configurator and README in point 4. None of the contract text or scope changes.

## Sources

- `.blt/docs/0b95efb46d/review/round-03/audit-lead.md` is the only audit report. Both findings are taken.
- `.blt/docs/0b95efb46d/review/round-03/handoff.md`
- `.blt/docs/0b95efb46d/review/round-02/decision.md`
