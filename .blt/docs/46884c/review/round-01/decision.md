# Decision: B73, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Clarify loop/roles/lead.md in Basic English

- Change: Rewrite the changed lines in `loop/roles/lead.md` in simple Basic English (< 250 words) with one meaning: step 1 adds a finding for each ID in `Contract notes:` that is missing from `Contract notes` in `{{HANDOFF}}` or `not done` with no good reason; step 3 gives the person one short list of every contract or scope point with advice and records answers; step 4 states each change needs ID, place, exact change, and proof it is done. Update matching assertions in `tests/cli.rs` if text changes.
- Where: loop/roles/lead.md, tests/cli.rs
- Done when: `loop/roles/lead.md` is clear Basic English under 250 words, matches B73's per-ID `Contract notes` rule, and all README gates pass.

### D2 (P3) Remove repeated rule and unclear text in loop/roles/supervisor.md

- Change: In step 2 of `loop/roles/supervisor.md`, state the `changes needed` fix-and-audit rule (including the change-by-hand case) once in short Basic English, remove the repeated block and unclear `ask what to do first` under `one more audit`, and update matching assertions in `tests/cli.rs`.
- Where: loop/roles/supervisor.md, tests/cli.rs
- Done when: Step 2 has no repeated fix-and-audit block, clear Basic English with fewer tokens, and all README gates pass.

### D3 (P3) Restore clarity and Basic English in loop/roles/dev.md and loop/roles/architect.md

- Change: In `loop/roles/dev.md` (< 350 words), keep `required` checks, name contract or decision items in step 1, state `fingerprint` runs after the last check, and replace `omit` with a simple Basic English word. In `loop/roles/architect.md`, replace `Leave internal code details to the developer.` with simple Basic English without `internal`. Update matching assertions in `tests/cli.rs` if text changes.
- Where: loop/roles/dev.md, loop/roles/architect.md, tests/cli.rs
- Done when: Both files use short, clear Basic English (`loop/roles/dev.md` < 350 words) with one meaning, and all README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

None.

## Sources

- .blt/docs/46884c/review/round-01/audit-lead.md (lead, changes needed)
