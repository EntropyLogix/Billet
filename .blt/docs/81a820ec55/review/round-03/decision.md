# Decision: B135, round 03

## Verdict

changes needed

## Changes

### D1 (P2) Keep the expected result in each note

- Change: Accept `lead-1`. Fit each finding in one `blt note` without
  losing where it is, what is wrong, or what result is needed.
- Where: `loop/bin/loop:5645-5652`, `tests/cli.rs:31322-31333`.
- Done when: A long finding with its expected result at the end yields
  one note that real `blt` accepts. The note still has the place,
  problem and expected result. The other notes are not changed.

### D2 (P2) Do not post an empty finding

- Change: Accept `lead-2`. Do not use an empty `Finding:` line as a
  note. If there are no findings, keep the refusal with the report path
  and do not offer a comment.
- Where: `loop/bin/loop:5649-5657,5699-5719`.
- Done when: A lead reply with only an empty `Finding:` and the
  changes-needed verdict gives no preview, no consent prompt and no
  post, even if the input is `yes`.

### D3 (P2) Print the path of a kept partial report

- Change: Accept `lead-3`. Print the report directory when at least one
  report was saved and will be kept, even if the lead audit fails.
- Where: `loop/bin/loop:5476-5484,5751-5782,6293-6305`.
- Done when: After an extra report is written and the lead gives no
  valid verdict, receive still refuses and prints the path to the kept
  extra report. A later run for the same PR still clears it.

### D4 (P3) Bring the contributor guide up to date

- Change: Accept `lead-4`. Tell the author to use the commands from the
  comment in the fork's main checkout. Reopen only a closed issue.
- Where: `CONTRIBUTING.md:44-51`.
- Done when: The guide agrees with `loop/README.md` on the new steps
  and does not tell an author to reopen an open issue.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All four findings were reproduced in local tests or probes. |

## Decided by the person

No change to the contract. No design or architecture step was requested.

## Sources

- B135 description, round 03 `handoff.md`, and round 02 `decision.md`.
  Both changes from round 02 passed their checks.
- Round 03 `audit-lead.md`: accepted `lead-1` through `lead-4`.
  There were no other auditor reports.
