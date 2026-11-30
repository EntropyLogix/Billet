# Decision: B26, round 02

## Verdict

changes needed: one P3. D1–D3 of round 01 are done, the gates pass, and
every contract point is protected by killed mutants except the case of the
`accepted` and `no findings` keywords. Contract point 2 was clarified by the
person without a code change.

## Changes

### D1 (P3) Test keyword case for `accepted` and `no findings`

- Change: contract point 1: a verdict that starts with none of the keywords
  is shown as `unrecognized verdict`; the keywords are lowercase. Today the
  tests check this only for `Changes needed`. Add cases where the verdict
  starts with `Accepted` and with `No findings` (for example `Accepted` and
  `No findings.`), for a report in the overview, and `Accepted` for a
  decision (overview line and its `Next:`, which is the lead continuing the
  round).
- Where: `tests/cli.rs`, the verdict tables of `crew_review_loop` (report 3
  and the decision). `crew/bin/crew` only if a test shows a defect.
- Done when: those verdicts are shown as `unrecognized verdict`, and each of
  these mutants of `verdict()` in `crew/bin/crew` fails
  `cargo test --locked --test cli -- crew`: `accepted | accepted[!A-Za-z]* |
  Accepted*)` and `'no findings' | 'no findings'[!A-Za-z]* | 'No findings'*)`.
  The README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-2: the round view hides the headings of a report in progress | The person decided to keep the behavior; contract point 2 now says headings are shown only for a report or decision that is not `in progress`. No change. |
| Mutant M14 (placeholder hard-coded in the code) survives alone | Equivalent to the current template; with the template changed (M14a, M14b) it is killed, because the test reads `crew/templates/`. |
| CRLF documents would count the placeholder | Not verified, not seen in real data, not in the contract; no change. |

## Decided by the person

- Round view of a report in progress (2026-11-30): `###` headings of
  findings and changes are shown only for finished reports and decisions,
  consistent with the counts in the overview and with the rule that a report
  in progress is not a result. Contract point 2 of B26 was rewritten
  accordingly; no change for the developer.

## Sources

- `.blt/docs/041ec1/review/round-02/audit-lead.md` (lead-1 → D1, lead-2 →
  person)
- The person's answer in the lead's session (lead-2)
- `blt show B26` (contract, point 2 updated in this round)
- Code read in `/config/workspace/Billet-b26` at the handoff fingerprint
  `HEAD 1b271b374eee4216e0bd0694d93458f037bccc12 diff 5adba3926465
  untracked e69de29bb2d1`, confirmed by `blt-crew fingerprint` there. The
  handoff records no `Worktree:` line, so crew's `Code:` line in Root
  reported a change; hand over the next round by running `blt-crew dev B26`
  in that worktree, so the handoff records it.
