# Decision: B29, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Move B29 into its own linked worktree

- Change: AGENTS.md requires every issue on its own branch in a linked
  worktree. Create `../Billet-b29` on a branch named `b29-<short-slug>` from
  the current `main`, move B29's changes there (`README.md`,
  `crew/README.md`, the heading-level line in `tests/cli.rs`), and remove
  them from the main checkout's working tree. Leave every other change in
  the main checkout (the `.blt/` files of other issues, `stash@{0}`)
  untouched. Make the D2-D6 changes in the worktree.
- Where: `/config/workspace/Billet` (main checkout) to `../Billet-b29`.
- Done when: `git worktree list` shows `../Billet-b29` on the B29 branch;
  `git status --short -- README.md crew/README.md tests/cli.rs` in the main
  checkout prints nothing; the next round is handed over by running
  `blt-crew dev B29` and `blt-crew fingerprint` in `../Billet-b29`, so the
  handoff records `Worktree:` and `Branch:` lines.

### D2 (P2) One source per fact in crew/README.md

- Change: the loop section is the only place that states the person-facing
  rules. Remove from "Role details" what "The loop" already says: the
  `status ID` description and the rule that every role ends with the
  `Next:` line (now `crew/README.md:114-118`), and the sentence "Start each
  role in a new session for each round and keep that session for the round"
  (now `crew/README.md:163-164`). Keep in "Role details" only what the loop
  does not state (refusals carry `Next:`, when a report counts as finished,
  reopening the lead and extra auditors, the rest of the session paragraph).
- Where: `crew/README.md`.
- Done when: each of these three facts appears exactly once in
  `crew/README.md` (`grep -c 'new session for each round' crew/README.md`
  prints 1), and `blt-crew flow` still prints the loop section with the
  table, the session rule, who closes, and what `status` and `flow` show.

### D3 (P2) README.md links to crew instead of restating it

- Change: in "Optional: blt-crew", say what crew is (an optional review
  skill for Claude Code, Codex, Devin and Antigravity), that the `blt`
  binary does not depend on it, how to install it (`crew/install.sh`), and
  link to `crew/README.md` for the loop and to
  `crew/README.md#worktrees` for worktrees. Remove the five numbered loop
  steps, the `status` sentence and the worktree paragraph, which
  `crew/README.md` already states. The test
  `readme_documents_antigravity_integration_contract` requires the sentence
  "In Google Antigravity (`agy`), start a role with `/blt-crew dev ID`" in
  `README.md`: either keep that one sentence, or move it and adjust only
  that fragment of the test.
- Where: `README.md` ("Optional: blt-crew", now lines 448-482);
  `tests/cli.rs` only if the Antigravity sentence moves.
- Done when: no fact of `crew/README.md` "The loop" or "Worktrees" is
  restated in `README.md`; the section links to both; all links resolve
  (relative paths and heading anchors); the full test suite passes.

### D4 (P2) Test that `flow` prints only the person's part of the loop

- Change: extend the `flow` check in `crew_review_loop` so it does not only
  compare `flow` with the README section it reads: assert that the output
  contains the rules contract point 3 names (new session per role and round,
  the person closes, what `status` and `flow` show) and none of crew's
  internals (for example the worktree, layout and install text).
- Where: `tests/cli.rs`, `crew_review_loop` (now lines 6316-6329).
- Done when: both mutants fail the test: M3a, deleting the `## Worktrees`
  heading line in `crew/README.md` (the worktree text joins the loop
  section); M3b, deleting the sentence "Start each role in a new session …
  after the lead's decision." from "The loop".

### D5 (P3) Give role details their own section and fix the `flow` pointer

- Change: make "Role details" a `##` section of its own after the loop,
  not a subsection of "Layout". In "Layout", replace "(`blt-crew flow`
  prints the section above)" with a reference to "The loop".
- Where: `crew/README.md` (now lines 94-112).
- Done when: `grep -n '^#' crew/README.md` shows "Role details" at `##`;
  no text says "the section above" for `flow`; `flow` output is unchanged.

### D6 (P3) Label the install commands and state the Rust version once

- Change: in Install, put one short line before each command naming when to
  use it (Homebrew on macOS or Linux, the shell installer on macOS or Linux
  without Homebrew, PowerShell on Windows). State "Rust 1.89 or newer" in
  one place only, either Install or Installation details, with a link from
  the other.
- Where: `README.md` "Install" (now lines 12-30) and "Installation details"
  (now line 91).
- Done when: each install block is preceded by its platform; `grep -c '1.89
  or newer' README.md` prints 1; the Install section still fits on a
  screen.

### D7 (P3) Handoff evidence from the handed-over tree

- Change: run the gates in `../Billet-b29` after the last edit and copy the
  counts the gates print.
- Where: the round 02 handoff.
- Done when: the test counts in the handoff match `cargo test --locked`
  and `cargo +1.89 test --locked` on the fingerprinted tree (round 01
  claimed 51 and 50 CLI tests; the current tree runs 47).

## Rejected points

| Point | Reason |
| --- | --- |
| Mutant M1 (section order in README.md not tested) | The person decided: no tests for README structure, in B29 or elsewhere. Order verified by the audit. |
| Mutant M2 (duplicated facts not tested) | The person decided: no test. D2 and D3 fix the duplicates found. |
| Mutant M4a (flags in the command reference not tested) | The person decided: no test. No command line in the reference changed in B29. |
| Mutant M4b (Quick start commands not tested) | The person decided: no test. The Quick start was run end to end and closes `B1`. |
| Mutant M4c (link anchors not tested) | The person decided: no test. All 7 local links resolve now. |
| Contract 5 (outline approval not recorded) | The person confirmed they approved the outline before the text was moved. |
| Code changed after the handoff (08:26 UTC) | The person says another session touched the main checkout and B29's content did not change. D1 prevents a repeat. |

## Decided by the person

- Contract 5: the person approved the heading outline of `README.md` and
  `crew/README.md` before the text was moved.
- Survived mutants M1, M2, M4a, M4b, M4c: rejected entirely; no tests for
  README structure, command forms or links, and no separate proposal.
- The code change after the handoff came from another session in the main
  checkout and does not affect B29.

## Sources

- `.blt/docs/3d8d19/review/round-01/audit-lead.md` (findings lead-1 to
  lead-7, mutants M1 to M4c). No other auditor reports existed in round 01.
