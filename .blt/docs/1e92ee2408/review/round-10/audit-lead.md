# Audit: B112, round 10 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B112` says the code matches the handoff: HEAD
`ef57d5ea02bb6e67c23f8224878a974d43387122`, diff `8e10c8ccdb02`,
untracked `e69de29bb2d1`. The audit is against the contract as the
person changed it today (navigator note 13:08:21): submodules are out
of scope; with a gitlink the closer refuses as before (main checkout)
or runs the gates again (branch mode). This replaces D1 of round 09.

## Findings

None.

## Verified claims

Gates, run in `/config/workspace/Billet-b112` with the default TMPDIR:
`cargo fmt --all -- --check`: exit 0.
`cargo clippy --locked --all-targets -- -D warnings`: exit 0.
`cargo test --locked`: 13 + 306 passed, 0 failed.
`sh -n loop/bin/loop`: exit 0.

Contract points, from the diff against HEAD (all changes are not
committed):

- Main checkout, HEAD moved forward, diff and untracked the same: goes
  on (`loop/bin/loop:1629`, `main_code`). Only `.blt` changed: `Gates:
  still valid`; other files changed in the range or in any commit's
  diff from its first parent: `Gates: run again` (`main_gate_range`,
  1527). The header lists the commits. Tests:
  `loop_closer_main_accepts_a_blt_only_forward_move` (14798),
  `loop_closer_main_runs_the_gates_again_after_a_code_move` (14905).
  Finish refuses while the gates are due
  (`loop_closer_main_finish_requires_gates_for_late_code`, 14934).
- Diff changed, or old HEAD not an ancestor: refused
  (`loop_closer_main_rejects_changed_code_despite_a_forward_move`
  15308, `loop_closer_main_rejects_a_diverged_head_with_the_same_code`
  15337).
- Branch mode: `close ID --check-base` compares GATED and NEW itself,
  and `--gates-passed CHECK` keeps NEW (`close_gate_command`, 1958).
  The role text only names the commands. Tests:
  `closer_merges_again_when_main_moves` (14519) and its callers.
- Submodules: `has_gitlink` (1395) looks at the index and the given
  trees. Main: a gitlink in the old HEAD, new HEAD, the index or the
  worktree tree turns the new path off, so the closer refuses as before.
  Branch: a gitlink in HEAD0, GATED, NEW, the branch tip or the
  worktree index gives `Gates: run again`. The code that checked
  submodule contents is gone (`grep -n check_submodule_commits
  loop/bin/loop`: no match). Tests:
  `loop_closer_main_refuses_a_forward_move_with_a_submodule` (14653),
  `loop_closer_branch_runs_the_gates_again_with_a_submodule` (14667).
- Round 09 D1: replaced by the person's decision; the code for it is
  removed, as the new contract says.
- Text (role files, README): Basic English, says only what to run.
  Checked by reading.

Mutants, in a copy of the worktree in a temporary directory, each run
on the tests of its point:

| Mutant | Caught by |
| --- | --- |
| M1: main, gitlink check dropped | `loop_closer_main_refuses_a_forward_move_with_a_submodule` |
| M2: branch, gitlink check dropped | `loop_closer_branch_runs_the_gates_again_with_a_submodule` |
| M3: main, a code change never makes the gates due | 8 main tests, among them `..._runs_the_gates_again_after_a_code_move` |
| M4: main, ancestor check dropped | `loop_closer_main_rejects_a_diverged_head_with_the_same_code` |
| M5: branch, base diff dropped (always still valid) | `closer_merges_again_when_main_moves` (both forms), `loop_closer_gate_commands_need_a_pending_check` |
| M6: main, diff and untracked compare dropped | 8 main tests, among them `..._rejects_changed_code_despite_a_forward_move` |
| M7: finish does not stop when the gates are due | 4 finish tests |
| M8: commits since the handoff not printed | 6 main tests |
| M9: per-commit check of the range dropped | `..._requires_gates_for_changed_and_reverted_history` |

No point without a mutant has a new behavior test; text points need
none.

Probes (tests added only in the temporary copy, Closer harness):

- A: the handoff has an untracked nested Git repository in the main
  checkout, then a `.blt`-only commit: refused ("the code of B1 is not
  the code of the last handoff").
- B: the handoff stages a new submodule (`git submodule add`, not
  committed), then a `.blt`-only commit (committed with a pathspec):
  refused, the same message.
- C: a repository with a submodule; `close` runs once (code matches the
  handoff), then main moves. This is the older path ("the accepted
  change of round 01, not yet committed"), not the new one. With a
  `.blt`-only commit it goes on with `Gates: still valid`; with a code
  commit it goes on with `Gates: run again`. With the loop of the base
  commit (before B112) both cases also go on, with no gate check. So
  this is the behavior from before this issue, now with the gate check
  added; it is not the new path and not a finding.

## Not verified

- Branch mode does not block finish when `--check-base` was skipped;
  the contract asks only that blt-loop prints the result and keeps NEW,
  and the role text says to run it. Not a finding.
