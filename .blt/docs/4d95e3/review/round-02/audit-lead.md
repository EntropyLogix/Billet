# Audit: B30, round 02 (lead)

## Verdict

changes needed

Every item of the round-01 decision is done, the gates pass, and the
mutants for D1 to D4 are killed. The checks for the new large-work rule
are word lists: three plausible mutants that bring back "a new issue for
a part" survive (lead-1). One crew README paragraph was not wrapped again
(lead-2). The worktree holds `.blt` changes that the person does not want
on the branch (lead-3).

## Code state

`Code:` from crew: matches the handoff (HEAD 10982e9, diff 8459653310e0,
no untracked files). I audited the worktree `/config/workspace/Billet-b30`.
Mutants ran in a copy under the session scratch directory (`.git` link
removed), deleted afterwards.

## Findings

### lead-1 (P3) The tests for the large-work rule are word lists that a new sentence passes

- Where: `tests/cli.rs:7180-7192` (architect output: three positive
  sentences, refused words "split", "separate issues", "each part");
  `tests/cli.rs:2588-2632` (`start_covers_workflow_rules_in_order`: tokens
  in order, refused words "split", "separate issues", "each need
  approval"); no check of the designer's permission line.
- Problem: round-01 D5 and D6 ask that a test fails if crew or `blt start`
  again tells an agent to make issues for parts of one issue's work. The
  tests only look for fixed words, so a sentence with other words that
  says the same thing passes. TESTING.md "Assertions": where the contract
  defines an output, compare the whole output.
- Reproduce (each in a copy, `cargo test --locked -q --no-fail-fast`,
  exit 0):
  - R8: in `crew/roles/architect.md` after "The developer does every step
    in this issue." add "When a step is large, create a new issue for it
    with `{{BLT}} add` and link it with `{{BLT}} dep add`."
  - R10: in `crew/roles/designer.md` change "`{{BLT}} add` (only for
    proposals outside this issue's\nscope)" to "`{{BLT}} add` (parts and
    proposals)".
  - R11: in `src/instructions.rs` after "not in new issues. " add "When a
    step is large, give it its own issue and a dep. "
- Expected: each of R8, R10 and R11 makes a test fail. The architect's
  step 5 and the permission lines of the architect and the designer in
  the rendered role output, and the large-work bullet of `blt start`, are
  compared as whole text, not as a list of words.

### lead-2 (P3) A crew README paragraph is not wrapped again

- Where: `crew/README.md:145-149`.
- Problem: round-01 D8 asked to wrap changed paragraphs like the text
  around them, and the handoff says the same fault was fixed elsewhere.
  In this paragraph "outside the issue's scope becomes a separate
  proposal." ends early and "Both are optional; ..." starts a new line in
  the middle of the paragraph; "`design.md` and `architecture.md` under
  `Read:`. The developer" also ends early.
- Reproduce: `sed -n 136,152p crew/README.md` in the worktree.
- Expected: the paragraph is wrapped like the text around it (no line
  over 80 characters, no short line in the middle), with the same
  meaning.

### lead-3 (P2) The worktree changes 32 `.blt` files that the branch must not commit

- Where: the worktree `/config/workspace/Billet-b30`, `.blt/open/*.md`
  and `.blt/closed/*.md`.
- Problem: the person decided in this session that the B30 branch does
  not commit `.blt`; the `parent` lines are removed on `main` at
  integration, from every issue file of the main registry (see the
  decision). `git log 10982e9..HEAD` is empty (no commit yet), but
  `git diff --name-only HEAD -- .blt | wc -l` gives 32: the worktree
  removes the `parent: null` line from 32 issue files, and a commit of
  the work would carry them.
- Reproduce: `git -C /config/workspace/Billet-b30 diff --stat HEAD -- .blt`.
- Expected: `git diff HEAD -- .blt` in the worktree is empty, and no
  test depends on the repository's own `.blt` (I found none:
  `tests/cli.rs` does not read it).

## Verified claims

Gates (run by me in the worktree):

- `cargo fmt --all -- --check` → exit 0.
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0.
- `cargo test --locked` → 11 unit + 74 integration tests pass, exit 0.

Round-01 decision items:

- D1: done. `tests/cli.rs:8652-8664` compares the whole normalized
  `show --json` of B1; the key order matches SPEC.md "Read JSON"
  (SPEC.md:509-519, `claim_id` excluded). Mutant R1 (M9) killed.
- D2: done. `check_lifecycle_action` seeds four linked issues for
  `approve` and `revise` (`tests/cli.rs:4003-4024`) and compares every
  other file (`tests/cli.rs:4073-4084`). Mutants R2, R3, R4 killed.
- D3: done. `CREW_REMOVED_RULES` (`tests/cli.rs:6996`) is checked on the
  lowercased output of every role in `only_role`. Mutants R5, R6 killed.
- D4: done. `encode` of number 0 is refused in
  `issue::tests::frontmatter_scalars_are_strict_and_name_the_field`.
  Mutant R7 (M4) killed.
- D5: text done (read in the diff: `architect.md` step 5, permission
  lines of `architect.md` and `designer.md`, `## Steps` in the template,
  `role_proposal` `Write:` line, crew README row and paragraph). The test
  is weak: see lead-1 (R8, R10 survive). R9 killed.
- D6: text done (`src/instructions.rs`, SPEC.md:127-130 and :384-393,
  README.md:427-440, read by me). The test is weak: see lead-1 (R11
  survives). R12 killed.
- D7: done. `git diff .blt/open/4d95e3.md` in the main checkout: only the
  large-work paragraph and the parenthesis of contract item 3 changed;
  items 1, 2, 4 and the first paragraph are the same.
- D8: done for SPEC.md and README.md (no added prose line over 80
  characters; SPEC.md:142-143 "`list` and `ready` warn"). Not done in
  crew/README.md: lead-2.

Other checks:

- `git grep -i -E 'subtask|--parent|splitting|ancestor|descendant|\btree\b'`
  outside `.blt` and `tests/cli.rs`: only the two "Billet has no
  subtasks" rules, `git` working tree, `cargo tree`, and
  `Path::ancestors` in `src/store.rs`.
- The branch binary on a copy of `main`'s committed `.blt`
  (`BLT_DIR=... blt check`) → exit 1, `unknown frontmatter key "parent"`
  for every file with the line (34 files). This is item 2 working, and it
  is why the person set the integration rule in the decision.

Mutants (one copy of the worktree, each with
`cargo test --locked -q --no-fail-fast`):

| Mutant | Contract point | Result |
| --- | --- | --- |
| R1 `show` JSON adds `"parent":null` | 1, D1 | killed (`numbers_follow_the_configured_prefix`) |
| R2 `approve` opens proposed dependents | 1, D2 | killed (`lifecycle_transition_matrix`) |
| R3 `revise` returns open dependents to proposed | 1, D2 | killed (`lifecycle_transition_matrix`) |
| R4 `approve` opens proposed blockers | 1, D2 | killed (`lifecycle_transition_matrix`) |
| R5 `role_proposal` prints `blt tree` | 3, D3 | killed (`crew_review_loop`) |
| R6 `role_proposal` `Write:` offers `add --parent` | 3, D3 | killed (`crew_has_no_subtask_rules`, `crew_review_loop`) |
| R7 `validate` allows number 0 | 1, D4 | killed (`frontmatter_scalars_are_strict_and_name_the_field`) |
| R8 architect: a new issue for a large step | 3, D5 | survived → lead-1 |
| R9 template `## Steps` → `## Parts` | 3, D5 | killed (`crew_review_loop`) |
| R10 designer: `add` for parts and proposals | 3, D5 | survived → lead-1 |
| R11 `blt start`: own issue for a large step | 3, D6 | survived → lead-1 |
| R12 `blt start`: large-work sentence removed | 3, D6 | killed (`start_covers_workflow_rules_in_order`) |
| R13 `decode` skips a `parent` line | 2 | killed (`damaged_registry_by_problem_kind`, codec tests) |
| R14 `encode` writes `parent: null` | 2 | killed (48 tests) |

The other round-01 mutants (M1-M3, M5, M6, M8, M10-M14, M16-M18) were
killed or equivalent in round 01; the product code they touch did not
change in this round (the handoff names only tests, docs, crew, and
`src/instructions.rs` and `src/issue.rs` tests), and R13 and R14 repeat
M12 and M18.

## Not verified

- macOS and the MSRV toolchain (`cargo +1.89 test --locked`): I ran the
  suite only on Linux with the installed stable toolchain. Confirmed by:
  the same command on those platforms.
- Integration onto the current `main` (7924c48): not done in this round
  by the person's decision; the steps are in the decision. Confirmed by:
  a clean `blt check` with the new binary on `main` after integration.
