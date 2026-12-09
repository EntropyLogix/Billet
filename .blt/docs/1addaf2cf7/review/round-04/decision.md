# Decision: B116, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Keep the issue branch still when a retry finds no conflict

- Change: If `--approve-conflict KEY` does not stop at the same conflict on the same target, leave the branch tip, index and files as before the retry. This includes a retry that Git ends with success. Refuse without saving a yes. Keep the current path for a matching stop.
- Where: `loop/bin/loop:2248-2266`, `tests/cli.rs:15441`.
- Done when: A test gets a key for a conflict, sets `git config merge.default union` without moving either tip, and retries with that key. It checks that the retry refuses, the issue branch and file stay as before, the worktree is clean, and no approval or report is written. The matching-key, moved-target and wrong-stop tests still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

No change to the contract or scope was asked for or made. D1 keeps the rule that a yes covers only the conflict shown.

## Sources

- `audit-lead.md`: `lead-1` accepted as `D1`. No other audit reports this round.
- B116 contract, `handoff.md`, and the decisions from rounds 01 to 03.
