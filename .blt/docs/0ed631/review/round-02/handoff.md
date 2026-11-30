# Handoff: B27, round 02

## Summary

Round 02 applies both decision items in the linked worktree
`/config/workspace/Billet-b27` (branch `b27-crew-prompt-dedup`): the
language rule in `crew/roles/common.md` again says template headings stay
unchanged (D1), and a new test checks that subtask rules appear only in
`crew/roles/splitting.md` (D2). Nothing else changed since round 01.

## Changes

- D1: `crew/roles/common.md:7-8` now reads "keep the template's headings
  unchanged (neither translated nor reworded), and add no sections." The
  rest of the paragraph is as in round 01.
- D2: new test `crew_subtask_rules_only_in_splitting` in
  `tests/cli.rs:6184-6227`, placed just before `crew_review_loop`. It reads
  every `*.md` in `crew/roles/` except `splitting.md`, collapses whitespace
  (so wrapped lines match), and fails if any of them contains `--parent`,
  `approved together`, ``start(s) `open` ``, ``start(s) `proposed` `` or
  `start(s) as proposals`. As a sanity check it asserts that
  `splitting.md` does contain `--parent`, `approved together` and
  ``starts `open` ``, and that `architect.md`, `designer.md` and `dev.md`
  are among the checked files. The allowed command lists
  ("`{{BLT}} add` (subtasks and proposals)", "`{{BLT}} dep add`"), the
  blocker sentence in `architect.md` step 5, and "it starts as a proposal"
  for unrelated work in `dev.md` do not trip it (the test passes on the
  current prompts).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `sed -n 1,10p crew/roles/common.md` shows lines 7-8: "keep the template's headings unchanged (neither translated nor reworded), and add no sections."; gates below pass |
| D2, current prompts | `cargo test --locked --test cli crew_subtask_rules_only_in_splitting`: `test result: ok. 1 passed` (assertions at `tests/cli.rs:6206` and `tests/cli.rs:6220-6223`) |
| D2, mutant M1 | M1 applied to `crew/roles/architect.md` step 5 exactly as in the decision; same command: `architect.md repeats the subtask rule "--parent" from splitting.md`, `test result: FAILED`, exit 101; file restored afterwards |
| D2, mutant M2 | M2 applied to `crew/roles/dev.md` **Subtasks** exactly as in the decision; same command: ``dev.md repeats the subtask rule "start `open`" from splitting.md``, `test result: FAILED`, exit 101; file restored afterwards |

## Checks run

In `/config/workspace/Billet-b27`, after the last edit:

- `cargo fmt --check`: exit 0
- `cargo clippy --all-targets --locked -- -D warnings`: exit 0, no warnings
- `cargo test --locked`: exit 0; 11 + 47 tests passed, 0 failed

## Disputed

None.

## Unrelated problems recorded

None.

Fingerprint: HEAD 1b271b374eee4216e0bd0694d93458f037bccc12 diff 75a7c36d8161 untracked e69de29bb2d1
