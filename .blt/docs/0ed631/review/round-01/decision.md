# Decision: B27, round 01

## Verdict

changes needed

## Changes

All changes are in the linked worktree `/config/workspace/Billet-b27`
(branch `b27-crew-prompt-dedup`), where the round-01 code is.

### D1 (P2) Keep "template headings unchanged" in the language rule

- Change: the language paragraph in `crew/roles/common.md` dropped
  "unchanged" from "keep the template's headings unchanged". Contract
  item 2 lists "template headings unchanged" as part of the rule, and crew
  reads verdicts by the literal heading `## Verdict` (`crew/bin/crew:223`),
  so a translated heading hides the verdict from `blt-crew status`. State
  again that template headings are kept unchanged, that is, neither
  translated nor reworded. Keep the paragraph brief and keep every other
  element of it as it is now.
- Where: `crew/roles/common.md:3-8`.
- Done when: the paragraph says template headings stay unchanged; the rest
  of its meaning is as in round 01; `cargo fmt --check`, `cargo clippy
  --all-targets --locked -- -D warnings` and `cargo test --locked` pass.

### D2 (P3) A test that subtask rules appear only in `splitting.md`

- Change: add a test that fails when a role prompt other than
  `crew/roles/splitting.md` states how subtasks are created or approved:
  it contains `--parent`, "approved together", or says that subtasks start
  `open`, `proposed`, or as proposals. The command lists of architect and
  designer ("`{{BLT}} add` (subtasks and proposals)", "`{{BLT}} dep add`")
  and the blocker sentence in `architect.md` step 5 are allowed and must
  not trip the test. No other prompt-text tests are required (the person's
  decision on lead-2).
- Where: `tests/cli.rs`, next to the existing crew prompt tests.
- Done when: the test passes on the current prompts and fails for each of
  these two mutants:
  - M1: in `crew/roles/architect.md` step 5, after "by the splitting
    guideline below.", add "Create subtasks with `{{BLT}} add TITLE
    --parent {{ID}} --body TEXT`; they start as proposals and are approved
    together with {{ID}}."
  - M2: in `crew/roles/dev.md`, **Subtasks**, replace "the person agrees,
    then" with "the person agrees; they start `open`, because {{ID}} is
    approved. Then".

  The handoff names the test and records both mutant runs.

## Rejected points

| Point | Reason |
| --- | --- |
| — | No point was rejected in this round. |

## Decided by the person

- lead-2 (tests do not protect contract points 1–4): require a test for
  contract point 1 only (D2); no tests for the language rule, `SKILL.md`,
  or line reflow.

## Sources

- `.blt/docs/0ed631/review/round-01/audit-lead.md` (lead-1 → D1, lead-2 →
  D2)
- No other auditor reports existed when this decision was written.
