# Decision: B30, round 02

## Verdict

changes needed

All eight items of round 01 are done and the gates pass. The tests for
the large-work rule still let a sentence with new words through (D1), one
crew README paragraph is not wrapped (D2), and the person decided that the
branch does not carry `.blt` changes (D3).

## Changes

### D1 (P3) The large-work rule is compared as whole text

- Change: replace the word lists that check the large-work rule with
  whole-text comparisons of the same parts, in the existing tests (no new
  test; TESTING.md "A stronger test replaces weaker checks"):
  - the architect's rendered step 5 ("5. **Large work.** ..." up to
    "6. **Finish.**") and the permission paragraph of the architect and of
    the designer ("Of the commands that change the registry, ..."), in
    the role output of `crew_review_loop`;
  - the large-work bullet of `blt start` (from "- Large work stays in one
    issue" to the end of that line), in
    `start_covers_workflow_rules_in_order`.
  Normalize whitespace the same way the test already does for the
  architect (`split_whitespace` and `join`). Remove word checks that the
  new comparison makes useless.
- Where: `tests/cli.rs` `crew_review_loop` (around lines 7176-7192) and
  `start_covers_workflow_rules_in_order` (around lines 2588-2632).
- Done when: each of these mutants makes `cargo test --locked` fail, and
  the product text is unchanged:
  - R8: in `crew/roles/architect.md`, after "The developer does every
    step in this issue." add "When a step is large, create a new issue
    for it with `{{BLT}} add` and link it with `{{BLT}} dep add`."
  - R10: in `crew/roles/designer.md`, change "`{{BLT}} add` (only for
    proposals outside this issue's scope)" to "`{{BLT}} add` (parts and
    proposals)".
  - R11: in `src/instructions.rs`, after "not in new issues. " add "When a
    step is large, give it its own issue and a dep. "

### D2 (P3) Wrap the crew README paragraph again

- Change: wrap the paragraph that starts "The designer and the architect
  work only on `proposed` issues" like the text around it. Now "outside
  the issue's scope becomes a separate proposal." and "`design.md` and
  `architecture.md` under `Read:`. The developer" end early, and "Both are
  optional; ..." starts a new line in the middle of the paragraph. Keep
  the meaning.
- Where: `crew/README.md:136-151`.
- Done when: no line of that paragraph is over 80 characters and no line
  in its middle ends early.

### D3 (P2) The branch does not change `.blt`

- Change: restore the 32 issue files under `.blt/open/` and
  `.blt/closed/` in the worktree to `HEAD` (they now only drop the
  `parent: null` line). The `parent` lines are removed on `main` at
  integration (see "Decided by the person"), not on this branch. Do not
  touch the registry in `/config/workspace/Billet`.
- Where: the worktree `/config/workspace/Billet-b30`, `.blt/`.
- Done when: `git -C /config/workspace/Billet-b30 diff HEAD -- .blt` and
  `git -C /config/workspace/Billet-b30 status --short .blt` print nothing,
  and the README gates still pass. Say in the handoff that the branch
  changes no `.blt` file.

## Rejected points

| Point | Reason |
| --- | --- |
| Rebase onto the current `main` in round 03 | The person's decision: integration happens after acceptance, with the steps below. |

## Decided by the person

- Integration (decided in the lead's session for round 02). After B30 is
  accepted, and only while no other session writes to the registry:
  1. rebase the branch onto `main` (`git rebase main`, then
     `git merge --ff-only`);
  2. remove the `parent` line from every issue file of the main
     registry (`.blt/open/*.md` and `.blt/closed/*.md` in
     `/config/workspace/Billet`), not only from 1154ad, 6433a1 and
     91ed2a: the old `blt` adds the line to every issue it writes until
     the new one is installed;
  3. run `blt check` with the new binary on the main registry: it must
     say the registry is clean;
  4. install the new `blt` at once;
  5. commit `.blt` on `main`.
- The B30 branch does not commit `.blt` (D3). The person asked the lead to
  check this: the branch has no commit yet (`git log 10982e9..HEAD` is
  empty), but the worktree changes 32 `.blt` files.

## Sources

- `.blt/docs/4d95e3/review/round-02/audit-lead.md` (lead-1 to lead-3;
  mutants R1 to R14).
- No other auditor reports in this round.
- The person's answers in the lead's session for round 02 (above).
