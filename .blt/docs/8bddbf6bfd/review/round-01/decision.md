# Decision: B110, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Release notes say how roles of blt-loop 1.4.4 keep working

- Change: from finding 2-1. The sentence "Roles of blt-loop 1.4.4 keep working with this `blt`." says what the changed contract point says: their `--if-version` works, and they take V from the `Hash:` line. Make no other change to code or texts.
- Where: `packaging/notes/v1.4.5.md:12-13`.
- Done when: the notes have that sentence with that meaning, in Basic English; `git grep` of the old words outside `.blt` and `tests` finds no new places; the gates from the README pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Print the old `Version:` line in `blt show` for one release (option B of 2-1) | The person chose A: the old word would stay visible in every `blt show`. |

## Decided by the person

- 2-1: option A (answer "A, tak" in `.blt/docs/8bddbf6bfd/questions/04-lead.md`). Changed contract point, in "Change", third item: "Roles of blt-loop 1.4.4 keep working with this `blt`." is now "Roles of blt-loop 1.4.4 keep working with this `blt`: their `--if-version` works, and they take V from the `Hash:` line." The person approved the new text; the lead ran `blt update B110` and left the note.

## Sources

- `.blt/docs/8bddbf6bfd/review/round-01/handoff.md`
- `.blt/docs/8bddbf6bfd/review/round-01/audit-2.md`: 2-1 accepted (reproduced, see audit-lead).
- `.blt/docs/8bddbf6bfd/review/round-01/audit-lead.md`: no findings of its own.
