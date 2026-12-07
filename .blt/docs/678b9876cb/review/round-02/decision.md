# Decision: B114, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Check the refusal command name outside paths

- Change: Accept `lead-1`. Check the command name in the refusal prefix. Do not reject `bin/loop` when it is part of a file path. Keep the exact `session one` refusal check, with the skill path and `Next:` line.
- Where: `tests/cli.rs:7722-7738`, `tests/cli.rs:12463-12476`.
- Done when: `loop_session_one_checks_the_loop_file_and_the_agents` passes with fresh `TMPDIR` paths under `tmp/` that include `workspace` and `bin/loop`. Both full suite runs and the README gates still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The only finding is accepted. |

## Decided by the person

None. No contract or scope change.

## Sources

- B114 contract (`blt show B114`).
- Round 01 `decision.md`.
- Round 02 `handoff.md` and `audit-lead.md`. No other auditor reports.
