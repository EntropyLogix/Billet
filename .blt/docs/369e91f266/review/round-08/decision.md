# Decision: B136, round 08

## Verdict

changes needed

## Changes

### D1 (P3) Give one rule for worktree reuse after reopen

- Change: In the paragraph on reuse, say that `dev` keeps a place
  from a handoff of the current run of the issue, in both modes.
  A reopen starts a new run, so older handoffs do not set its place.
  Keep the rule for moving the place within one run.
- Where: `loop/README.md:426-432`. Accepts `lead-1`.
- Done when: The two paragraphs agree that the first worktree round
  after reopen starts from current main and that a handoff in that
  run sets the place for later rounds. No code or test change is
  needed; `tests/cli.rs:25745-25759` already checks this behavior.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The one finding needs a change. |

## Decided by the person

No new decision. No change to the contract or scope.

## Sources

- `blt show B136`
- `handoff.md`, round 08
- `decision.md`, round 07
- `audit-lead.md`, round 08 (`lead-1`)
- `blt-loop status B136`: only the lead report in round 08
