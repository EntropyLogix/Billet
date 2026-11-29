# Splitting into subtasks

Splitting is good practice where it helps, not an obligation.

- **When.** Split when a part has its own acceptance criteria, can be
  reviewed and integrated on its own, and leaves `main` passing the
  repository's checks. Do not split consecutive steps of one change. When
  in doubt, do not split.
- **Scope.** A subtask only divides the contract of {{ID}}. Work outside
  it is a separate proposal (`blt add TITLE --body TEXT`, without
  `--parent`).
- **Approval.** A subtask follows its parent's approval: under an approved
  parent it starts `open`; under a `proposed` parent it starts `proposed`
  and is approved together with the parent.
- **How.** Create each part with `blt add TITLE --parent {{ID}} --body TEXT`
  and its own contract with acceptance criteria. Record order between
  parts with `blt dep add`.
