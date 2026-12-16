# Decision: B157, round 06

## Verdict

changes needed

## Changes

### D1 (P1) Use the skill name Codex reads from YAML

- Change: Make the shared check read the front matter name as Codex
  does, not as a list of text forms. Keep the current roots and checks.
  Keep updates of installer-owned aliases working.
- Where: `src/loop/skill.rs:538-585` and the name check tests in
  `tests/cli.rs`. Accepts `lead-1`.
- Done when: The same test also puts `"name": quick-check` in a skill
  in `task-folder`. `loop/install.sh --codex --alias=quick-check`
  exits 1 with `Next:` and leaves home and project trees unchanged.
  Local Codex `skills/list` shows one enabled `quick-check` before and
  after. The existing plain and nested name cases, alias updates and
  README gates still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The only finding in the lead report is accepted. |

## Decided by the person

No new decision. Keep the contract and scope. Fix name reading, not
the list of names or roots. Keep the alias text, tools, update and
removal, and the install without an alias.

## Sources

- `blt show B157` (hash `1ae394777f3bd711`).
- `handoff.md` and `audit-lead.md` in round 06, and `decision.md` in
  round 05.
- `blt-loop status B157` listed no other auditor reports. The decision
  uses only the round 06 lead report.
