# Handoff: B30, round 02

## Summary

All eight items of the round-01 decision are done. The tests now catch an
extra key in `show --json` (D1), a change to linked issues by `approve` or
`revise` (D2), a removed command in rendered crew output (D3), and an
encode of `number: 0` (D4). Large work now stays in one issue everywhere:
crew roles, template (`## Steps`), crew README (D5), `blt start`, SPEC.md,
README.md (D6), and the B30 description (D7). SPEC.md and README.md
paragraphs are wrapped again (D8).

## Changes

- D1: `tests/cli.rs` `numbers_follow_the_configured_prefix` compares the
  whole `show --json` text of B1, normalized with the shared `normalize`
  helper (key, times), with the shape of SPEC.md "Read JSON". No new test.
  `cmd_show` is unchanged.
- D2: `tests/cli.rs` `check_lifecycle_action`: the `approve` and `revise`
  rows (every start status) seed four linked issues: blockers of the target
  in `proposed` (1a2001) and `open` (1a2002), and dependents of the target
  in `proposed` (1a2003) and `open` (1a2004). After a successful command,
  every file in `.blt/` except the target's is byte for byte the same.
  Refusals already compared the whole tree.
- D3: `tests/cli.rs`: one list `CREW_REMOVED_RULES` (subtask, --parent,
  splitting, ancestor, `blt tree`, `` `tree` ``) is used by
  `crew_has_no_subtask_rules` (files) and by `only_role` in
  `crew_review_loop` (the rendered output of designer, architect,
  developer, auditor and lead, lowercased).
- D4: kept the guard; added a level-1 case to
  `issue::tests::frontmatter_scalars_are_strict_and_name_the_field`:
  `encode` of an issue with number 0 fails with "field number must be a
  positive integer".
- D5: `crew/roles/architect.md` step 5 rewritten (large work stays in this
  issue; never create issues for parts; steps and order go in `## Steps`
  of the architecture document; the developer does every step in this
  issue; work outside the contract is a separate proposal, not linked as a
  part; `dep add {{ID}} BLOCKER` only for work that exists or is outside
  the scope and must come first). Permission lines of `architect.md` and
  `designer.md`: `add` only for proposals outside this issue's scope.
  `crew/templates/architecture.md`: `## Steps` after `## Affected code`.
  `crew/bin/crew` `role_proposal` `Write:` line: "proposals outside the
  scope of ID". `crew/README.md`: step 0b row and architect paragraph.
  `crew_review_loop` checks the architect output names the rule and does
  not say "split", "separate issues" or "each part", and that the created
  architecture document has `## Steps`.
- D6: `src/instructions.rs`: the "Split large work ..." sentence is gone;
  one bullet says large work stays in one issue with its steps in the
  issue's documents, and gives the blocker rule once (exists or outside
  the scope and must happen first; `blt add` if it has no issue yet; then
  `blt dep add ID BLOCKER`, ID waits for BLOCKER; then `blt note` on your
  issue and `blt unclaim ID`). SPEC.md "Billet has no subtasks" rule and
  agent-instructions list say the same. README.md "Dependencies": the
  `first`/`second` example is removed; the prerequisite example stays.
  `start_covers_workflow_rules_in_order` checks the new tokens in order and
  refuses "split", "separate issues" and "each need approval".
- D7: B30 description rewritten in the main checkout's registry with
  `blt update B30 --body -`: the large-work paragraph and the parenthesis
  of contract item 3 state the D5/D6 rule; the rest of the text is the
  same.
- D8: SPEC.md "`list` and `ready` warn" (no comma); rewrapped SPEC.md
  `claim ID --force` ("issue's own"), "Read JSON" ("returns the"), the
  on-disk field list, and README.md "Behind every handle" (127 chars). In
  the same way I also rewrapped the round-01 paragraphs that had the same
  fault: SPEC.md "Issue Documents" ("Any files and"), the testing list
  ("closed issues keep their numbers; a"), and README.md "Read commands"
  (83 chars).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:8652-8664` (assert_eq on the whole normalized `show --json`). Mutant M9 (`\"parent\":null,` after `\"priority\":{},` in `cmd_show`), run in a copy of the worktree: `cargo test --locked -q --no-fail-fast` exit 101, failing `numbers_follow_the_configured_prefix`. |
| D2 | `tests/cli.rs:4003` (linked seed), `tests/cli.rs:4073-4084` (assert "changed another issue"). Mutant M7 (`cmd_approve` sets proposed dependents to open) and the revise mutant (`cmd_revise` sets open dependents to proposed): `cargo test --locked -q --no-fail-fast` exit 101 for each, failing `lifecycle_transition_matrix`. |
| D3 | `tests/cli.rs:6996` (`CREW_REMOVED_RULES`), `tests/cli.rs:7058` (check in `only_role`). Mutant M15 (`printf '       %s tree %s\n' "$BLT" "$ID"` after the `Read:` line in `role_proposal`): `cargo test --locked -q --no-fail-fast` exit 101, failing `crew_review_loop`. |
| D4 | `src/issue.rs:850-855`. Mutant M4 (`if issue.number == 0` → `if false`): `cargo test --locked -q --no-fail-fast` exit 101, failing `issue::tests::frontmatter_scalars_are_strict_and_name_the_field`. |
| D5 | `tests/cli.rs:7182` (architect output names the rule), `tests/cli.rs:7187` (no "split"/"separate issues"/"each part"), `tests/cli.rs:7201` (`## Steps` in the created document). Probe: one line "If the work is too large, split it into separate issues." added to `crew/roles/architect.md` → `crew_review_loop` fails at `tests/cli.rs:7185`. `grep -rn -i -E 'split large\|separate issues' crew/` → no match. |
| D6 | `tests/cli.rs:2588` (new tokens in order), `tests/cli.rs:2629` (refused words). Probe: the old sentence "Split large work in the same way, into separate issues that each need approval." put back in `src/instructions.rs` → `start_covers_workflow_rules_in_order` fails at `tests/cli.rs:2630`. `grep -n -i -E 'split large\|separate issues\|is split' SPEC.md README.md src/instructions.rs` → no match. |
| D7 | `cd /config/workspace/Billet && blt show B30`: paragraph 2 and contract item 3 state the new rule; items 1, 2, 4 and the first paragraph are unchanged. No test (registry text). |
| D8 | `git diff -U0 SPEC.md README.md \| grep '^+' \| awk 'length>81'` → no prose line (only a table row in crew/README.md and shell code in `crew/bin/crew`); SPEC.md:142-143 now read "`list` and `ready` warn". No test (prose). |

## Checks run

In `/config/workspace/Billet-b30`, after the last edit:

- `cargo fmt --all -- --check` → exit 0
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0
- `cargo test --locked --lib --test cli` → 11 + 74 passed, exit 0
- `cargo +1.89 test --locked` → 11 + 74 passed, exit 0
- Mutants M9, M7, revise mutant, M15, M4 and the D5/D6 probes: each run
  in a scratch copy of the worktree (deleted afterwards), each made the
  tests fail as listed above.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b30
Branch: b30-remove-subtasks
Fingerprint: HEAD 10982e9d5bcedd40896c8e5b97c02ea01b77d07f diff 8459653310e0 untracked e69de29bb2d1
