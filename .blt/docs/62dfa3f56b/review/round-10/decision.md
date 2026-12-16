# Decision: B159, round 10

## Verdict

changes needed

## Changes

### D1 (P1) Keep files that take the place of checked chapter notes

- Finding: `lead-1` accepted.
- Where: `src/loop/navigate/edits.rs`, chapter removal, and
  `src/loop/navigate/batch.rs`, removal plan and commit.
- Change: A checked path is not proof that the file at that path is
  still the checked note. Refuse chapter removal if a different file
  took the place of a checked note. Keep it and roll back the edit.
- Done when: A test pauses after reading a real topic, moves the
  topic out, and puts foreign bytes at its old path. Removal refuses,
  gives no success text and keeps the foreign file and the rest of
  the notes, including `current.md`, the index and metadata, as they
  were at resume. Keep the existing new-path and recovery checks.

### D2 (P1) Keep foreign history during topic and thread removal

- Finding: `lead-2` accepted.
- Where: `src/loop/navigate.rs`, thread file staging for
  `remove topic` and `remove thread`, and the batch that writes history.
- Change: Do not rewrite a file that was absent when history was
  read just because it is there at write time. If the edit needs to
  make history, refuse rather than replace an unchecked file.
- Done when: Tests add a foreign `history.md` during topic and
  thread removal, after the tool checks for history. Its bytes stay
  the same. If either command refuses, no other file changes and
  there is no success text. Include a 1.5.x case where a closed
  thread still needs a history file; that case must refuse and keep
  all files at their state when the command resumes. Keep the
  existing removal, legacy and recovery checks.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 08 D1-D5 | The contract removed the Git file reader. |
| Round 09 `lead-1`, `lead-2` | The person put the shared lookup faults in B168. Do not change `issue::locate` in B159. |

## Decided by the person

No new decision or contract change in this round. Keep the round 09
scope decision. D1 and D2 enforce the existing rule that `remove`
must not remove foreign files. The round 09 guide change is done.

## Sources

- Round 10 `audit-lead.md`: only report, `lead-1` and `lead-2`.
- B159, `design.md`, `architecture.md`, round 10 `handoff.md` and
  round 09 `decision.md`.
