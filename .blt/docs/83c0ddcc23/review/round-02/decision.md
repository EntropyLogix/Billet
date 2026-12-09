# Decision: B143, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Keep an empty BLT_DIR override

- Change: Keep a set but empty `BLT_DIR` in the printed `Next:` command. Keep quoting non-empty values as literal text and keep the old command read only.
- Where: `loop/bin/loop:178-180`, the refusal tests in `tests/cli.rs`. Accepts `lead-1`.
- Done when: A test exports the path of another registry, runs the old name with `BLT_DIR=` and checks that neither registry changes. Running the printed command in the same shell claims only the issue in the current project. The literal `~` test and the README gates pass.

### D2 (P1) Keep the same copy of blt-loop

- Change: Have the refusal name the copy of the script that ran. Use bare `blt-loop` only if it resolves to that copy. Keep the old command read only and preserve its arguments and registry.
- Where: `loop/bin/loop:17-23`, `loop/bin/loop:174-177`, the refusal tests in `tests/cli.rs`. Accepts `lead-2`.
- Done when: A test puts a different copy without the new names on `PATH` at `skills/blt-loop/bin/loop` and runs the new script by path. The old name leaves the issue open. Running the printed command starts the correct role from the new copy. The refusal tests and the README gates pass.

## Rejected points

None.

## Decided by the person

No contract or scope change was needed.

## Sources

- `blt show B143`
- `handoff.md`
- Round 01 `decision.md`
- `audit-lead.md` (the only audit report this round)
