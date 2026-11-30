# Audit: B30, round 03 (lead)

## Verdict

accepted

Every item of the round-02 decision is done, the gates pass on stable and
on 1.89, and the mutants of round 02 that survived (R8, R10, R11) are now
killed. Three new mutants that add a sentence outside the compared
passages survive (lead-1); the person decided to reject that point and
accept B30.

## Code state

`Code:` from crew: matches the handoff (HEAD 10982e9, diff 50177642fb54,
no untracked files). I audited the worktree `/config/workspace/Billet-b30`.
Mutants ran in a copy under the session scratch directory (`.git` link
removed), deleted afterwards.

## Findings

### lead-1 (P3) A sentence added outside the compared passages passes the tests

- Where: `tests/cli.rs:2606` (`start_covers_workflow_rules_in_order`
  compares only the large-work bullet) and `tests/cli.rs:7169`, `:7185`,
  `:7191` (`crew_review_loop` compares only the architect's step 5 and
  the permission paragraphs).
- Problem: the large-work rule is now compared as whole text where it is
  stated, but a sentence that brings back "an issue for each step" in
  another part of the same text is caught only by the refused-word lists,
  and other words pass.
- Reproduce (each in a copy, `cargo test --locked -q --no-fail-fast`,
  exit 0):
  - R15: in `crew/roles/architect.md` after "do not append." (step 3)
    add "Give each large step its own issue with `{{BLT}} add`."
  - R16: in `src/instructions.rs` after "if you will not continue." add
    " Give a large step its own issue."
  - R17: in `crew/roles/designer.md` after "which issues are ready for
    their approval (`{{BLT}} approve ID`)." add "Create one issue for
    every step of large work."
- Expected: none; rejected by the person (see the decision). Recorded so
  the residual risk is known.

## Verified claims

Gates (run by me in the worktree):

- `cargo fmt --all -- --check` → exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings` → exit 0.
- `cargo test --locked` → 11 unit + 74 integration tests pass, exit 0.
- `cargo +1.89 test --locked` → 11 + 74 pass, exit 0.

Round-02 decision items:

- D1: done. `passage` (`tests/cli.rs:2632`) takes the text from a start
  marker to an end marker and normalizes whitespace. Read by me: the
  designer's permission paragraph (`:7169`), the architect's step 5
  (`:7185`) and permission paragraph (`:7191`), and the large-work bullet
  of `blt start` (`:2606`) are compared with `assert_eq!` against whole
  text. The start marker "Of the commands that change the registry, you
  may" does not match the shorter rule in `common.md` ("..., run only"),
  so the role paragraph is the one compared. Mutants R8, R10, R11 killed
  at exactly the lines the handoff names; product text unchanged
  (the strings of R8, R10, R11 occur nowhere in the worktree).
- D2: done. `crew/README.md:136-151`: longest line 78 characters, no
  line in the middle of the paragraph ends early, same meaning (read by
  me with line lengths).
- D3: done. `git diff --stat HEAD -- .blt` and `git status --short .blt`
  in the worktree print nothing.

Other checks:

- `git grep -i -E 'subtask|--parent|splitting|descendant'` outside `.blt`
  and `tests/cli.rs`: only the two "Billet has no subtasks" rules
  (README.md:436, SPEC.md:127). `crew/roles/` has no `splitting.md`.
- `blt tree B30` (the installed old binary): B30 has no subtasks.
- No other auditor report in this round (`blt-crew status B30`).

Mutants (one copy of the worktree, each with
`cargo test --locked -q --no-fail-fast`):

| Mutant | Contract point | Result |
| --- | --- | --- |
| R8 architect step 5: a new issue for a large step | 3, D1 | killed (`tests/cli.rs:7185`) |
| R10 designer: `add` for parts and proposals | 3, D1 | killed (`tests/cli.rs:7169`) |
| R11 `blt start`: own issue for a large step | 3, D1 | killed (`tests/cli.rs:2606`) |
| R13 `decode` skips a `parent` line | 2 | killed (`src/issue.rs:884`, `tests/cli.rs:5564`, `:6098`) |
| R15 architect step 3: own issue per large step | 3 | survived → lead-1 (rejected) |
| R16 `blt start` "Stopping" bullet: own issue per large step | 3 | survived → lead-1 (rejected) |
| R17 designer step 5: one issue per step | 3 | survived → lead-1 (rejected) |
| R18 architect: "Never create issues for parts ..." removed | 3, D1 | killed (`tests/cli.rs:7185`) |
| R19 `blt start`: "not in new issues" removed | 3, D1 | killed (`tests/cli.rs:2606`) |

The other mutants of rounds 01 and 02 (items 1 and 2) were killed there;
the handoff names only test, crew README and `.blt` changes in this
round, and R13 confirms that item 2 is still protected.

## Not verified

- macOS: I ran the suite only on Linux. Confirmed by: the same gates on
  macOS.
- Integration onto the current `main`: by the person's decision in round
  02 it happens after acceptance (see the round-03 decision). Confirmed
  by: a clean `blt check` with the new binary on `main` after the steps.
