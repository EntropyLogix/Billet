# Audit: B27, round 02 (lead)

## Verdict

accepted

## Code state

crew printed `Code: WARNING: CHANGED since the handoff` (handoff HEAD
1b271b3, diff 75a7c36d8161; now HEAD 096f3fe, diff 3f9b46fcf232). The cause
is the same as in round 01: crew ran from the main checkout
(`Root: /config/workspace/Billet`), not from the linked worktree where the
code is. The main checkout moved to 096f3fe (`Recommend a new session per
role and round`, only `crew/README.md`) and has its own uncommitted work.

I audited the code in `/config/workspace/Billet-b27`. There, `git worktree
list` shows HEAD 1b271b3 (branch `b27-crew-prompt-dedup`), as in the
handoff, and `git status --short` shows exactly six modified files
(`crew/SKILL.md`, `crew/roles/{architect,common,designer,dev}.md`,
`tests/cli.rs`), no untracked files. I did not recompute the fingerprint.
096f3fe touches none of these files, so `git rebase main` has no overlap
with B27.

## Findings

### lead-1 (P3) Prompt mutants outside D2's literal phrases survive

- Where: `tests/cli.rs:6184-6227` (`crew_subtask_rules_only_in_splitting`)
  and the prompts under `crew/`
- Problem: six of eleven mutants survive the full suite (M3, M5-M9 under
  "Verified claims"): a reworded subtask approval rule in `designer.md`,
  deleting the ancestor rule from `architect.md`, translating template
  headings, changing the reply language, changing the `SKILL.md` language
  rule, and an orphaned word in `designer.md`. The new test checks only the
  literal phrases D2 named.
- Reproduce: in a copy of the worktree, apply any of M3, M5-M9 and run
  `cargo test --locked`: exit 0.
- Expected: per the person's round-01 decision on lead-2, which required a
  test for contract point 1 only, in the form of D2, and no tests for the
  language rule, `SKILL.md`, or reflow. All six survivors fall within that
  decision, so no change is expected.

## Verified claims

- Gates (contract 5, handoff "Checks run"): in the worktree, `cargo fmt
  --check` exit 0; `cargo clippy --all-targets --locked -- -D warnings`
  exit 0; `cargo test --locked` exit 0, 11 unit tests and 47 tests in
  `tests/cli.rs` passed. The only test change is the new test (read in
  `git diff -- tests/cli.rs`); existing prompt tests are unchanged.
- D1 (round-01 decision): `crew/roles/common.md:7-8` reads "keep the
  template's headings unchanged (neither translated nor reworded), and add
  no sections." The rest of the paragraph (lines 3-7) is identical to round
  01's text as quoted in the round-01 audit: replies and crew documents in
  the issue description's language, the person's language when they write
  in another, the crew command and English instructions do not count, code,
  commands, identifiers, paths and quoted output kept.
- D2 (round-01 decision): test `crew_subtask_rules_only_in_splitting` at
  `tests/cli.rs:6184-6227`, before `crew_review_loop` (`:6230`). Assertions
  read at `:6206` (sanity on `splitting.md`) and `:6220-6223` (no rule
  phrase in other role prompts). It passes on the current prompts; the
  allowed command lists and the blocker sentence in `architect.md:29-30`
  do not trip it.
- Contract 1: `crew/bin/crew:445`, `:564`, `:645` load `splitting.md` for
  dev, lead, and architect/designer. The diff removes from `architect.md`,
  `designer.md` and `dev.md` only the creation command, the `open`/
  `proposed` start states and joint approval, all present in
  `crew/roles/splitting.md` ("Approval." and "How."); the role-specific
  parts (dev's proposal and what follows, the ancestor rule) remain.
- Contract 2: as D1 above.
- Contract 3: `crew/SKILL.md:32-37`: status/flow explanations go into "the
  language of your reply", and the last paragraph is the only rule that
  chooses that language. Consistent.
- Contract 4: `awk 'length($0)<40 && NF'` over `architect.md` and
  `designer.md` lists only headings, paragraph ends, and "6. **Finish.**
  Run" before a line holding one long command; `awk 'length($0)>80'` lists
  nothing. No orphaned words.
- Mutants (copy of the worktree in the project's `tmp/`, separate target
  directory, `cargo test --locked`, each mutant reverted before the next):
  - M1, contract 1 (round-01 decision M1, `architect.md` step 5): killed
    (`tests/cli.rs:6220`).
  - M2, contract 1 (round-01 decision M2, `dev.md` **Subtasks**): killed
    (`tests/cli.rs:6220`).
  - M3, contract 1: append "Subtasks stay proposals until the person
    approves {{ID}} with them." to `designer.md` step 5: survived (lead-1).
  - M4, contract 1: stop loading `splitting.md` for architect/designer
    (`crew/bin/crew:645`): killed (`tests/cli.rs:6279`, `crew_review_loop`).
  - M5, contract 1: delete the ancestor rule from `architect.md` step 5:
    survived (lead-1).
  - M6, contract 2: replace the headings clause with "translate the
    template's headings": survived (lead-1).
  - M7, contract 2: "in the language of the issue description" becomes
    "in English": survived (lead-1).
  - M8, contract 3: `SKILL.md` "Translate the explanations into the
    language of your reply." becomes "Present the output in English.":
    survived (lead-1).
  - M9, contract 4: break "tell" onto its own line in `designer.md` step 6:
    survived (lead-1).
  - M10, contract 5: drop `{{BLT}} unclaim {{ID}}` from `dev.md`
    **Subtasks**: killed (`tests/cli.rs:6707`, `crew_linked_worktree`).
  - M11, D2 sanity: drop "together" from `splitting.md` "approved together
    with the parent": killed (`tests/cli.rs:6206`).
- Handoff claims of the M1 and M2 runs: reproduced by M1 and M2 above.

## Not verified

- Whether agents follow the shorter language rule as reliably as the old
  one, for example in the final message, which the old text named
  explicitly. Confirming it needs live role sessions on an issue in another
  language; the meaning on paper is the same.
- The mutant copy in `/config/workspace/Billet/tmp/b27r02` was not deleted:
  the session's safety check refused the removal; a person needs to delete
  it.
