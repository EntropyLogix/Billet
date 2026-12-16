# Decision: B157, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Refuse names the agent already loads

- Change: Use the name Codex loads from `SKILL.md` in the active Codex
  roots, not just the skill directory name. Keep the current checks and
  allow an alias the installer owns to be updated as before. Use the
  shared name check in all installers.
- Where: `src/loop/skill.rs:519-535`, `src/loop/skill.rs:650-655`.
  Accepts `lead-1`.
- Done when: With `name: quick-check` in a skill in `task-folder` in an
  active Codex root, `loop/install.sh --codex --alias=quick-check`
  exits 1 with `Next:` and changes no files. Add a test for this case.
  The same probe with Codex `skills/list` still shows just the old skill.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The only finding in the lead report is accepted. |

## Decided by the person

No new decision. Keep the contract. The four changes from round 04
passed; do not add more names or roots for this finding.

## Sources

- `blt show B157` (hash `0de0a3814ab2ecca`).
- `handoff.md` and `audit-lead.md` in round 05, and `decision.md` in
  round 04.
- `blt-loop status B157` listed no other auditor reports.
