# Decision: B143, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Keep the same registry in the old name refusal

- Change: Keep the literal `BLT_DIR` value when the shell runs the `Next:` command. Keep the old command read only.
- Where: `loop/bin/loop:161-181`, `tests/cli.rs:11669-11741`. Accepts `lead-1`.
- Done when: A test sets `BLT_DIR` to a relative path that starts with a literal `~` and has a second registry at the shell-expanded path. The old name exits 2 without changing either issue. Running `Next:` in a shell claims only the intended issue. The README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |

None.

## Decided by the person

No change to the contract or scope was needed.

## Sources

- `blt show B143`
- `handoff.md`
- `audit-lead.md` (the only audit report this round)
