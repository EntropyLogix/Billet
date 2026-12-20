# Decision: B226, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Keep all state on command write errors

- Change: Stage the full add and change plan before publishing. On a write error, keep the old tracked queue state, issue state and wait marks for every ID. A wait write is part of the change, not a later step that may refuse a change already made.
- Where: `src/loop/cruise.rs:1085-1137` (lead-1).
- Done when: With B1 and B2 in the run and B3 to add, blocking B2's run write leaves all three states, the queue and roster as before. Blocking the wait write for a profile change leaves that issue as before. The same commands work when unblocked.

### D2 (P1) Keep a profile change whole after a kill

- Change: Publish the choice, role table, profile and session limits as one state change. If more than one file is needed, recover an interrupted change before the engine can use it or a command can show it. Keep both round limits.
- Where: `src/loop/cruise.rs:627-674,1117-1132` (lead-2).
- Done when: Kill the command between the writes and restart the engine. The displayed choice, next role, profile and session limits all agree on the old or new state; both round limits are unchanged.

### D3 (P1) Plan both queue race cases under the issue locks

- Change: Classify add and change from the rechecked queue, then check the effective plan before any write. If a live ID left the queue, handle it as an add if it can be added; otherwise refuse the command before writing. Keep the existing add-to-change behavior.
- Where: `src/loop/cruise.rs:920-975,1142-1166` (lead-3).
- Done when: A stop of B2 while a two-ID change waits for B1 cannot lead to a successful command that silently skips B2. The existing add race still keeps the live issue's sessions and other roles.

### D4 (P1) Refuse a partial role table on a role-only change

- Change: Require the mandatory role rows in the saved table before a role-only change. Do not require a gate or extra auditor and do not fill missing roles from the current loop file.
- Where: `src/loop/session.rs:449-474`; `src/loop/cruise.rs:1020-1032` (lead-4).
- Done when: Removing the required lead row makes a role-only change refuse without a write. A full table without a gate or extras still works.

### D5 (P1) Keep a profile name as data in issue state

- Change: Store and read the full profile name without letting any part of it become a role row. Add no new rule for profile names.
- Where: `src/loop/session.rs:286-327`; `src/loop/cruise.rs:1020-1032` (lead-5).
- Done when: A profile name with a line break can be selected, read back after restart and kept by a role-only change. The saved role table still has just the selected roles.

### D6 (P2) Use one meaning of the run's default in choice rows

- Change: Use the saved run default name for the choice marker on both add and change. Keep reading the requested profile's entries and session limits from the current file.
- Where: `src/loop/cruise.rs:803-805,999-1008` (lead-6).
- Done when: After changing the loop file's default from `one` to `two`, an add and a live change with `--profile two` both show `; profile two`. Selecting `one` with no `--role` still clears the choice marker and reads the current entries of `one`.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All six lead findings need changes. No other auditor report in this round. |

## Decided by the person

No new decision or contract text. All changes are within the current contract.

## Sources

- `blt show B226`, `architecture.md`, `contract-audit.md`, and round 01 `decision.md`.
- Round 02 `handoff.md` and `audit-lead.md` only; no other auditor report.
