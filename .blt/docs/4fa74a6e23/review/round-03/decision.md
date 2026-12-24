# Decision: B296, round 03

## Verdict

changes needed

## Changes

### lead-1 (P2) Record the approved `Loaded before` contract wording

- Place: B296 exact form [13] in the registry.
- Exact change: replace the old size sentence with the approved text from the round-02 decision: `The mark compact in Loaded before comes only from the loaded-days file, so it stays with --full, with an unreadable compact file, and when all sections fall back. The size of a day is what this load reads when it knows it. In Loaded before, a day kept compact is YYYY-MM-DD (N KB, compact) in a load without --full, where N is what this load would read for that day, including the normal size when the compact file is not used. In a --full load it is YYYY-MM-DD (compact). A day read now through its compact file is YYYY-MM-DD (N KB, compact) in Loaded now; a normal day is YYYY-MM-DD (N KB).`
- Proof: not done. `blt show B296` still prints the old line 69. This registry update needs the person's approval before `blt update`.

### lead-2 (P3) Make compact option usage consistent

- Place: `src/loop/help.rs:37` and the usage snapshot or test for top-level navigate usage.
- Exact change: print `compact [YYYY-MM-DD] [--draft | --write | --drop]` in `NAVIGATE_USAGE`, matching the compact command usage, text and README.
- Proof: not done. The top-level binary still prints `[--draft|--write|--drop]`.

### lead-3 (P3) Include draft notices in refused load output

- Place: `src/loop/navigate/load.rs:349` and `load_refused`.
- Exact change: pass the computed draft notices to the refusal path and print them after warning lines before the refusal, with a forced-failure test for an existing draft and a load-file write error.
- Proof: not done. `load_refused` currently receives only `talk.warnings` and cannot print `notices`.

## Rejected points

None.

## Decided by the person

No new answer was received in this supervised session. The exact contract replacement under lead-1 was approved in round 02 and is repeated here for the required registry update. No update was run without a new approval in this session.

## Contract points changed by the person's decision

- Point 8 and exact form [13] use the round-02 `Loaded before` decision. The code and README implement it, but the registry text is still old.

## Sources

- `.blt/docs/4fa74a6e23/review/round-03/audit-lead.md`
- `.blt/docs/4fa74a6e23/review/round-03/audit-gate.md`
- `.blt/docs/4fa74a6e23/review/round-02/decision.md`
- `.blt/docs/4fa74a6e23/review/round-03/handoff.md`
