# Questions: architect, B99

## Question

What makes a new version of an issue for `blt update ID ... --if-version V`?

1. **Recommended:** V is a hash of the whole issue file (16 hex digits, FNV-1a 64). Every change makes a new V: description, title, priority, number, release, notes, history, claim, status, dependencies, deferral, hand edits, Git merges. A note or claim by another session after your `blt show` also refuses your update; you read again and write again. Simple, one meaning, the time in the refusal is the time of that change.
2. V is a hash of only the fields that `update` writes (title, priority, description, release, number). A note, claim or status change does not refuse an update. But the time in the refusal can then be the time of a later note, not of the change that made the conflict.

Not `updated_at`: it has one-second steps, can be `null`, and a hand edit does not change it.

Details: `.blt/docs/3d08b5/architecture.md`, section "Risks and open questions". Answer 1 or 2 (or another rule).

## Answer

1. Roles take V from blt show right before they write, after their own claim and notes, so they are not refused for their own changes.
