# Decision: B226, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Put live add cleanup inside the change

- Change: Include any cleanup that can fail in the all-or-nothing change
  for a live add. A failure must not leave the new issue or any other
  change in the same command applied.
- Where: `src/loop/cruise.rs:1034-1038` (lead-1).
- Done when: Deny removal of a stale session file for B2 while adding B2
  and changing B1. The command fails, but all old files and the queue and
  roster stay as before. Unblock it and repeat; both changes take effect.

### D2 (P1) Keep old events and issue state if a new start fails

- Change: Publish the new cruise run only when the state of every ID can
  be saved. Do not read or remove an ended run until the start can go
  through. On an error keep the old state for all IDs.
- Where: `src/loop/cruise.rs:1335-1357` (lead-2).
- Done when: Block the second issue's state write, with and without an
  unread ended run. The new run does not exist, no new issue state or
  queue is left, and the old end and unread events are not lost.

### D3 (P1) Keep a change whole when moving an old run to the new format

- Change: Use one version of the issue state throughout the move from
  separate `roles` and `run` files. A restart must resolve a change that
  was stopped before both paths were put in place.
- Where: `src/loop/session_state.rs:594-619,720-751` (lead-3).
- Done when: Start with actual separate old files, change the issue's
  profile, and kill the command between the replacements. After restart
  the choice row, next role, profile and session limit agree on the old
  or new state. Both round limits stay the same.

### D4 (P1) Recheck the run as well as the queue before an add

- Change: Keep the run check valid through publication. If the run ended
  or was replaced while a command waited, check the command against the
  fresh run state or refuse before writing anything. Never publish to an
  ended run and then consume it as if it had no new issue.
- Where: `src/loop/cruise.rs:677,992-1038,1082-1083` and the engine end
  path (lead-4).
- Done when: Block the add of B2 on its issue lock while B1, the last
  issue in the run, stops. When the lock is released, a successful add
  must keep B2 in a live run; a refusal must leave state and unread
  events alone.

### D5 (P1) Store the full cruise default profile name

- Change: Store and read the saved default profile name as data. Compare
  it with the requested name without cutting or changing it. Add no new
  rule for profile names.
- Where: `src/loop/cruise.rs:464-489,1376-1417` (lead-5).
- Done when: With a line break in the saved default name, start with
  another profile. Adding and changing with the default name leave no
  own profile marker. An add with no option stores the full saved name
  and uses its table.

### D6 (P1) Refuse an add that needs a bad saved default role table

- Change: Before writing any ID, check that the saved default table used
  by an add has all required roles. Do not fill gaps from the current
  loop file. An explicit profile still uses its current entries.
- Where: `src/loop/cruise.rs:464-469,725-728,782-825` (lead-6).
- Done when: A missing, empty, foreign or unreadable default table makes
  an add without `--profile` fail before a write, with or without a
  `--role` option. The same add works with a sound saved table, or with
  an explicit valid profile.

### D7 (P2) Test an old run with separate files

- Change: Use a bare role table and separate old `run` settings in a
  compatibility test. Check a stored value that matters to the engine.
- Where: `tests/cli.rs:64656-64661` (lead-7).
- Done when: A split old state with a one-session cap waits for the agent
  while that agent runs for another issue. The test fails if the fallback
  read of `run` is removed.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No other auditor report. The findings are within the current contract. |

## Decided by the person

No new contract text or scope decision.

## Sources

- `blt show B226`, `architecture.md`, `contract-audit.md`, and round 01
  and 02 decisions.
- Round 03 `handoff.md` and `audit-lead.md`; no other round 03 report.
