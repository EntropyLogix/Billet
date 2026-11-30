# Decision: B26, round 01

## Verdict

changes needed: two P2 and one P3. The overview, the refusals, `Next:`,
the role verdicts, and the documents meet the contract, and the gates pass.
The round view with a decision is untested, the template placeholder
heading must not be counted (contract point 1 was extended by the person),
and leading zeros need a test past round 07.

## Changes

### D1 (P2) Test the round view of a round with a decision

- Change: add a test in `tests/cli.rs` that compares the whole output of
  `blt-crew status ID ROUND` for a round that has a decision. The decision
  has a multi-line `## Verdict` with an explanation after the keyword, at
  least two `###` headings under `## Changes`, and a `###` heading in
  another section. In the same round, one report has a verdict that starts
  with no keyword, for example `Changes needed`.
- Where: `tests/cli.rs` (`crew_review_loop` or a new `crew_*` test);
  product code `crew/bin/crew` `round_detail()` and `detail()` only if the
  test shows a defect.
- Done when: `assert_eq!` covers the decision's path, its whole verdict,
  only the headings under `## Changes`, and the unrecognized report's whole
  verdict section. Each of these mutants of `crew/bin/crew` fails
  `cargo test --locked --test cli crew`:
  `detail decision "$dir/decision.md" Findings` instead of `Changes`; an
  existing decision printed as `decision: none`; the decision's verdict
  section not printed; a report with `unrecognized verdict` printed as
  `in progress` in the round view.

### D2 (P2) Do not count the template placeholder heading

- Change: contract point 1, extended by the person in this round: a `###`
  heading identical to the template's placeholder heading as rendered for
  that document (`AUDITOR-1 (P?) Title` in a report, for example
  `lead-1 (P?) Title` or `2-1 (P?) Title`; `D1 (P?) Title` in a decision)
  is neither counted in the overview nor listed in the round view (point
  2). Read the placeholder from `crew/templates/audit.md` and
  `crew/templates/decision.md`, rendered the same way the template is,
  not written into `crew/bin/crew`. Any other heading counts, including a
  real one with `(P?)` such as `lead-2 (P?) Something` or
  `lead-1 (P?) Real title`.
- Where: `crew/bin/crew` (`items()`/`tally()` or the function that reads
  the headings); `tests/cli.rs`, where today `("no findings.", "no
  findings, 1 finding")` and `("accepted — nothing left", "accepted, 1
  finding")` expect the placeholder to be counted.
- Done when: a finished report with only the placeholder heading shows
  `no findings` (no count) in the overview and no heading line in the round
  view, and a decision `accepted` with only `### D1 (P?) Title` shows
  `decision: accepted`. A report with the placeholder plus
  `### 3-2 (P?) Real` shows `1 finding`. These mutants fail the tests:
  the placeholder still counted; every `(P?)` heading skipped; the
  placeholder of a different auditor (`lead-1 (P?) Title` in report 3)
  skipped; the placeholder text changed in `crew/templates/audit.md` while
  the code keeps skipping the old text (the test reads the template, or
  proves the code does).

### D3 (P3) Test leading zeros past round 07

- Change: add a test with at least 10 review rounds (`blt review` and
  `blt rework` in a loop) that runs `status ID 08`, `status ID 09`, and
  `status ID 010`.
- Where: `tests/cli.rs`.
- Done when: they show `Round 08`, `Round 09`, and `Round 10` with their
  directories. The mutant that passes `$2` unchanged to `round_name`
  (dash `printf '%02d'` reads `08`/`09` as invalid octal and `010` as 8)
  fails the test.

## Rejected points

| Point | Reason |
| --- | --- |
| Mutant M23 (`accepted*` in `next_step`) survives | Equivalent: `verdict()` returns only `accepted` for that branch. |
| Mutant M29 (round form removed from `crew/README.md`) survives | Contract point 5 asks for tests of points 1–3 only; point 4 holds in the code as read. |
| Handoff "Disputed": unrecognized decision verdict gives "the lead continues the round" | Kept: the lead has to fix the verdict before a rework or a close. |
| Handoff "Disputed": round view without `Issue:` and `Next:` | Kept: the contract says the round view shows that round only. |
| `###` lines inside fenced code blocks under `## Findings` are counted | Not verified on real data and not in the contract; no change. |

## Decided by the person

- Template placeholder headings (2026-11-30): do not count them. Skip only
  a heading identical to the rendered template heading
  (`<auditor>-1 (P?) Title`, `D1 (P?) Title`), preferably taken from
  `crew/templates/` and not written into the code. A real finding's
  heading with `(P?)` still counts. The contract of B26 (points 1 and 2)
  was updated accordingly; the change is D2.

## Sources

- `.blt/docs/041ec1/review/round-01/audit-lead.md` (lead-1 → D1,
  lead-2 → D3)
- The person's answer in the lead's session (→ D2)
- `blt show B26` (contract, updated in this round)
- Code read in `/config/workspace/Billet-b26` at the handoff fingerprint
  `HEAD 1b271b374eee4216e0bd0694d93458f037bccc12 diff b0428cfd3859
  untracked e69de29bb2d1`, confirmed by `blt-crew fingerprint` there.
