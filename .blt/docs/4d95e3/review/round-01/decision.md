# Decision: B30, round 01

## Verdict

changes needed

The removal itself is correct and the gates pass. Two contract points have
no test that can fail (D1, D2), and the person changed the model for
large work (D5 to D7).

## Changes

### D1 (P2) A test must see any extra key in `show --json`

- Change: add a case to an existing contract test that compares the whole
  `show --json` object, or at least its full ordered key list, with the
  shape in SPEC.md "Read JSON" (normalize times, keys, and `claim_id` with
  the shared helper). Do not add a new test for it.
- Where: `tests/cli.rs` (a test that already reads `show --json`, for
  example `numbers_follow_the_configured_prefix` or the lifecycle test);
  product code `src/commands.rs` `cmd_show` does not change.
- Done when: adding `\"parent\":null,` after `\"priority\":{},` in the
  `cmd_show` format string makes `cargo test --locked` fail (mutant M9).

### D2 (P2) A test must prove that `approve` and `revise` change only the named issue

- Change: in the lifecycle test, give the `approve` and `revise` rows a
  registry with other issues linked to the target: a dependent and a
  blocker, in `proposed` and in `open`. After the command, every file in
  `.blt/` except the target's is byte for byte the same as before.
- Where: `tests/cli.rs` `lifecycle_transition_matrix` /
  `check_lifecycle_action` (a case of the existing contract test, not a new
  test).
- Done when: these mutants each make `cargo test --locked` fail:
  `cmd_approve` also sets every `proposed` issue whose `depends_on` holds
  the target to `open` (M7); `cmd_revise` also sets every `open` issue
  whose `depends_on` holds the target to `proposed`.

### D3 (P3) The crew test must check what the roles print

- Change: the check for removed commands runs on the output of every crew
  role (the rendered `Read:` and `Write:` lines and instructions), not only
  on the literal text of `bin/crew`, where commands are built as
  `'%s tree %s'`.
- Where: `tests/cli.rs` `crew_review_loop` and/or
  `crew_has_no_subtask_rules`.
- Done when: adding `printf '       %s tree %s\n' "$BLT" "$ID"` after the
  `Read:` line in `role_proposal` of `crew/bin/crew` makes
  `cargo test --locked` fail (mutant M15).

### D4 (P3) The `number == 0` guard in `validate` needs a test or must go

- Change: either add a level-1 case to the codec tests that `encode` of an
  issue with number 0 is refused with "field number must be a positive
  integer", or remove the guard as unreachable.
- Where: `src/issue.rs` `validate` and its `#[cfg(test)]` module.
- Done when: there is no guard that a mutant (condition replaced by
  `false`, M4) can change without a test failing.

### D5 (P2) crew: large work stays in one issue

The person's decision (see below) changes the crew model for large work.

- Change:
  - `crew/roles/architect.md` step 5: the architect never creates issues
    for parts of this issue's work. If the work is large, the architect
    divides it into steps, with their order, in the architecture document,
    and the developer does them in the same issue. Work outside this
    issue's contract that the architect finds is a separate proposal
    (`{{BLT}} add TITLE --body TEXT`), not linked as a part. Use
    `{{BLT}} dep add` only for other work that already exists or is outside
    the scope and must happen first. Write it in simple Basic English
    (AGENTS.md), with a clear word order.
  - The permission lines of `architect.md` and `designer.md`: `{{BLT}} add`
    is for proposals outside this issue's scope only.
  - `crew/templates/architecture.md`: add a `## Steps` section (the steps
    of the work and their order, for the developer in this issue) in place
    of the removed `## Subtasks`.
  - `crew/bin/crew` `role_proposal` `Write:` line and `crew/README.md`
    (step 0b row and the architect paragraph): the same rule, with no
    "separate issues for large work".
- Where: the files named above.
- Done when: no text in `crew/` tells an agent to split this issue's work
  into separate issues; the architect output names the `## Steps` rule;
  `crew_review_loop` and `crew_has_no_subtask_rules` pass, and a test checks
  that the architect role output does not tell the agent to create issues
  for parts.

### D6 (P2) `blt start`, SPEC.md, README.md: the same rule, said once

- Change:
  - `src/instructions.rs`: remove "Split large work in the same way, into
    separate issues that each need approval." Say that large work stays in
    one issue and its steps go in the issue's documents. Give the blocker
    rule once (fixes lead-6): work that already exists or is outside the
    issue's scope and must happen first is a separate issue and a blocker
    (`blt add`, then `blt dep add ID BLOCKER`, which means ID waits for
    BLOCKER); then add that work as a blocker, leave a `blt note`, and
    `blt unclaim ID`. No "it" that can point to two things.
  - SPEC.md: the "Billet has no subtasks" rule (around line 127) and the
    agent instructions list (around line 385) say the same as the new
    `blt start` text.
  - README.md "Dependencies": the same rule; the `first`/`second` example
    shows two separate pieces of work, not the parts of one issue, or is
    removed.
- Where: `src/instructions.rs`, SPEC.md, README.md, and
  `start_covers_workflow_rules_in_order` in `tests/cli.rs`.
- Done when: `start_covers_workflow_rules_in_order` checks the new tokens in
  order and fails if the text again says to split large work into separate
  issues; no text in SPEC.md, README.md, or `blt start` says so.

### D7 (P3) Record the decision in the description of B30

- Change: rewrite the description of B30 with
  `cd /config/workspace/Billet && blt update B30 --body -` (in the main
  checkout's registry): the paragraph "Large work is split instead into
  ordinary issues linked with `blt dep add` ..." and contract item 3 "(ordinary
  issues plus `blt dep add`)" say the new rule from D5 and D6. Keep every
  other part of the contract as it is.
- Where: the B30 issue (registry in `/config/workspace/Billet`).
- Done when: `blt show B30` states the rule from D5 and D6, and the
  contract items are otherwise unchanged.

### D8 (P3) Grammar and line wrapping

- Change: "`list` and `ready` warn" (no comma) at SPEC.md:142-143; wrap the
  changed paragraphs again like the text around them: SPEC.md:234
  ("issue's own"), SPEC.md:514 ("returns the"), SPEC.md:484 (field list,
  116 characters), README.md:217 (127 characters).
- Where: SPEC.md, README.md.
- Done when: none of the lines above is shorter than its paragraph needs
  or longer than 80 characters, and the meaning is the same.

## Rejected points

| Point | Reason |
| --- | --- |
| M16 (`tree` kept in `JSON_CMDS`) | Equivalent mutant: built and probed, `blt --json tree B1` and `blt tree B1 --json` still give `unknown command tree`, exit 2. No change needed. |

## Decided by the person

- lead-5 (what happens to an issue the architect finds too large): the
  work stays in one issue, or the issue cannot be closed; the architect may
  divide it only on paper, in the architecture document, and never opens
  separate tickets for this work. The supervisor (B35) runs one loop for
  one issue. Source: the person, in the lead's session for round 01.
- Scope of that rule: everywhere, not only in crew: crew roles, README and
  template (with a `## Steps` section), `blt start`, SPEC.md, README.md, and
  the description of B30. A separate issue plus `blt dep add` stays only for
  work that already exists or is outside the issue's scope; new scope is a
  separate proposal.

## Sources

- `.blt/docs/4d95e3/review/round-01/audit-lead.md` (lead-1 to lead-7; the
  mutant table M1 to M18).
- No other auditor reports in this round.
- The person's answers in the lead's session (above).
