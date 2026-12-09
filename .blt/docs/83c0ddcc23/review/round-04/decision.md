# Decision: B143, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Start the full role when replay uses a path with a line break

- Change: Keep line breaks in the script and registry paths through
  rule and template output. Print a working `status` command in the
  role rules, even when the script file name ends in a line break.
  Keep the old refusal on one `Next:` line and do not claim on refusal.
- Where: `loop/bin/loop:356-392,3489-3509` and the refusal tests.
  Accepts `lead-1`.
- Done when: Replay `designer ID` from a skill path with an inner line
  break, a script file name with a last line break, and a `BLT_DIR`
  path with a line break. Each old call leaves the issue as it was.
  Each replay claims the right issue, prints the designer rules with
  no error, and writes the filled `design.md` template. Run the
  `status` command from the role rules; it shows that issue.

### D2 (P2) Check the agent prompt for both session forms

- Change: Check that the stub agent gets `/blt-loop design ID` from
  `session one ID design` and `/blt-loop arch ID` from
  `session start ID arch`.
- Where: `tests/cli.rs:12799-12817,13687-13699`. Accepts `lead-2`.
- Done when: Both tests pass with the right prompt and the stored
  role names. Each test fails if its prompt tells the agent to run
  `audit ID` while the stored role stays the same. The README gates pass.

## Rejected points

None.

## Decided by the person

No change to the contract or scope was needed.

## Sources

- `blt show B143`
- `handoff.md`
- Round 03 `decision.md`
- `audit-lead.md` (the only audit report this round)
