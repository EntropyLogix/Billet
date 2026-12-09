# Decision: B143, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Keep literal paths in the role's status command

- Change: Replace template marks only in the template, not in values
  already put into it. Keep the literal script and registry paths in
  the role's one-line `status` command.
- Where: `loop/bin/loop:361-400` and the refusal replay tests.
  Accepts `lead-1`.
- Done when: Replay the old name with `BLT_DIR` set to a registry
  path with a line break and the literal text `{{MAIN_BRANCH}}`.
  Keep a second registry at the path where `{{MAIN_BRANCH}}` would
  become `none`. Both have the same open issue ID. The old call
  changes neither registry. Replay claims only the first issue,
  prints the full rules and writes the filled template. Running the
  `status` command from the rules reports the first issue as claimed
  by `designer`. The second issue stays open. The README gates pass.

## Rejected points

Do not change registry lookup for an unset `BLT_DIR` and a working
directory ending in a line break in this issue. The base `designer`
and the new replay both pick the same wrong registry in that case.
That is a separate registry lookup bug, not a change to role commands.

## Decided by the person

No change to the contract or scope was needed.

## Sources

- `blt show B143`
- `handoff.md`
- Round 04 `decision.md`
- `audit-lead.md` (the only audit report this round)
