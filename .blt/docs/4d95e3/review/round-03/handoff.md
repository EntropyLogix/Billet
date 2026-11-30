# Handoff: B30, round 03

## Summary

All three items of the round-02 decision are done. The large-work rule is
now checked as whole text in the existing tests, the crew README paragraph
is wrapped again, and the branch changes no `.blt` file. The README gates
pass.

## Changes

- D1: `tests/cli.rs` has a new helper `passage` (line 2632). It takes the
  text from a start marker up to an end marker and normalizes whitespace
  with `split_whitespace` and `join`, like the test already did for the
  architect.
  - `crew_review_loop`: the designer's permission paragraph ("Of the
    commands that change the registry, you may ..." up to the blank line)
    is compared as whole text (line 7169); the architect's step 5 (from
    "5. **Large work.**" up to "6. **Finish.**") and the architect's
    permission paragraph are compared as whole text (lines 7185 and 7191).
    `blt` is rendered as `cd <dir> && blt` (line 7164). The old list of
    three architect rule fragments is removed. The check that the
    architect output does not say "split", "separate issues" or "each
    part" stays, because it covers the whole role output, not only step 5.
  - `start_covers_workflow_rules_in_order`: the large-work bullet (from
    "- Large work stays in one issue" to the end of that line) is compared
    as whole text (line 2606). The ten order tokens inside that bullet are
    replaced by one token, "- Large work stays in one issue", which keeps
    the order check for the bullet. The checks for "subtask", "--parent",
    "split", "separate issues" and "each need approval" stay, because they
    cover the whole workflow text and AGENTS.md.
  - Product text is not changed.
- D2: `crew/README.md`, the paragraph "The designer and the architect work
  only on `proposed` issues ..." is wrapped again at 79 columns with the
  same words. Longest line: 78 characters; no line in its middle ends
  early.
- D3: the 32 `parent: null` deletions under `.blt/open/` and
  `.blt/closed/` in the worktree are reversed (reverse apply of exactly
  that diff). The branch changes no `.blt` file. The registry in
  `/config/workspace/Billet` is not touched.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 R8 | Mutant in `crew/roles/architect.md` (sentence added after "The developer does every step in this issue."): `cargo test --locked` exit 101, `crew_review_loop` fails at `tests/cli.rs:7185`. File restored after the run. |
| D1 R10 | Mutant in `crew/roles/designer.md` ("`{{BLT}} add` (parts and proposals)"): `cargo test --locked` exit 101, `crew_review_loop` fails at `tests/cli.rs:7169`. File restored. |
| D1 R11 | Mutant in `src/instructions.rs` ("When a step is large, give it its own issue and a dep." added): `cargo test --locked` exit 101, `start_covers_workflow_rules_in_order` fails at `tests/cli.rs:2606`. File restored. |
| D1 product unchanged | `grep -c "When a step is large" crew/roles/architect.md src/instructions.rs` prints 0 and 0; `grep -c "parts and proposals" crew/roles/designer.md` prints 0. Unmutated, both tests pass. |
| D2 | Rewrap script printed the paragraph with longest line 78; `cargo test --locked` passes (crew README is read by `crew_review_loop` for the flow section, which is outside this paragraph). |
| D3 | `git -C /config/workspace/Billet-b30 diff HEAD -- .blt` and `git -C /config/workspace/Billet-b30 status --short .blt` both print nothing (0 bytes). |

## Checks run

In `/config/workspace/Billet-b30`, after the last edit:

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked --lib --test cli`: 11 + 74 passed, exit 0.
- `cargo +1.89 test --locked`: 11 + 74 passed, exit 0.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b30
Branch: b30-remove-subtasks
Fingerprint: HEAD 10982e9d5bcedd40896c8e5b97c02ea01b77d07f diff 50177642fb54 untracked e69de29bb2d1
