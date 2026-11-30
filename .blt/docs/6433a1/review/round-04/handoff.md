# Handoff: B34, round 04

## Summary

Round 04 fixes D1–D5 of the round-03 decision. A closed issue whose
worktree still has code outside `.blt` is now refused with the point-8
refusal before any step, whatever the branch tip is (D2). The search for
the merge proof reads only commits of the main branch after the audited
base (D5). README and the branch step text describe point 8 (D3). New
tests check the full point-8 refusal after a removed branch, and that the
refusals change nothing (D4). The useless `format!` is gone (D1).

## Changes

- D1: tests/cli.rs:9325 — `c.refused("the commits of b1 are not the
  accepted change of round 01.")`, no `format!`.
- D2: crew/bin/crew `role_close`, branch mode (lines 881–887): after
  `check_code "$tip"` and the merge check, crew sets `uncommitted=yes` when
  the recorded worktree has changes outside `.blt`; a closed issue with
  `uncommitted=yes` or `merged=no` gets `closed_before_integration` before
  any step. The `start=1` choice uses the same `uncommitted` value.
- D3: crew/README.md Role details (lines 203–211): the sentence "A closed
  issue whose registry files are not committed gets only the registry
  step." is replaced by the point-8 rules (proof on the main branch →
  `blt close` counts as done and is not printed, the other steps that are
  not done are printed; no proof → refusal before any step, a person runs
  `blt reopen ID` or integrates by hand; the closer never integrates the
  code of a closed issue). crew/roles/closer-branch.md first paragraph:
  crew leaves out the steps before the first one not done and, for a
  closed issue, also step 6.
- D4: tests/cli.rs — new helpers `Closer::closed_by_hand`,
  `Closer::state` (HEAD of main, all branch tips, worktree list, main
  status, worktree status if it exists, issue status, handoff without the
  `Change:` line) and `Closer::refused_closed_unchanged` (full point-8
  refusal with `Next:`, state unchanged). New test
  `crew_closer_rejects_a_closed_issue_after_its_branch_was_removed`.
  `crew_closer_rejects_a_closed_unmerged_issue` uses
  `refused_closed_unchanged`; `crew_closer_rejects_a_removed_branch_before_merge`
  asserts its full refusal with `Next:` and the unchanged state.
- D2 test: new `crew_closer_rejects_a_closed_issue_with_uncommitted_branch_code`
  (`Closer` linked, no developer commits, `blt close` by hand right after
  the accepted round, then `blt-crew close`).
- D5: crew/bin/crew:756 `accepted_on_main` reads
  `git rev-list "$BASE..$MAIN_BRANCH"` instead of the whole history of the
  main branch.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | tests/cli.rs:9325; `cargo clippy --locked --all-targets -- -D warnings` → exit 0 (run by me) |
| D2 | `crew_closer_rejects_a_closed_issue_with_uncommitted_branch_code` (tests/cli.rs:9363) via `refused_closed_unchanged`: full refusal with `Next:` at tests/cli.rs:8841, unchanged HEAD of main, branch tip, worktree status and issue status at tests/cli.rs:8848. Mutant "closed check only `merged = no`" (old order): this test FAILED, other 13 closer tests passed (run by me). |
| D3 | `grep -n 'reopen' crew/README.md` → line 210 "integration, and a person reopens it (`blt reopen ID`) or integrates the"; crew/roles/closer-branch.md:3–6; full test suite passes (below) |
| D4 (a) | `crew_closer_rejects_a_closed_issue_after_its_branch_was_removed` (tests/cli.rs:9351): full point-8 refusal and unchanged state at tests/cli.rs:8841 and 8848. Mutant removing `[ "$STATUS" = closed ] && closed_before_integration` from the branch-missing path (crew/bin/crew:899): this test FAILED (run by me). |
| D4 (b) | `crew_closer_rejects_a_closed_unmerged_issue` (tests/cli.rs:9429) uses `refused_closed_unchanged` (tests/cli.rs:8841, 8848); `crew_closer_rejects_a_removed_branch_before_merge` (tests/cli.rs:9332): full refusal with `Next:` at tests/cli.rs:9340, state (incl. HEAD of main, handoff without `Change:`) at tests/cli.rs:9345, status `review` after it |
| D5 | Probe script outside the repository (a linked fixture like `Closer`, code committed, worktree removed, `git branch -D`, then `blt-crew close`): with this round's crew, 0 old commits before the base → 0.066 s, 1000 old commits → 0.077 s; with the round-03 `git rev-list "$MAIN_BRANCH"`, 1000 old commits → 22.5 s. Round 02 D3 mutants still fail tests: "branch missing → merged" (`accepted_on_main` replaced by `true`) → `crew_closer_rejects_a_removed_branch_before_merge` and `crew_closer_rejects_a_closed_issue_after_its_branch_was_removed` FAILED; `limit=1` in `accepted_on_main` → `crew_closer_resumes_committed_branch_after_main_moves` FAILED. |

## Checks run

Run by me in /config/workspace/Billet-b34 after the last edit, each with
exit code 0:

- `cargo fmt --all -- --check`
- `cargo test --locked --lib --test cli` (lib 11 passed, cli 90 passed)
- `cargo +1.89 test --locked` (lib 11 passed, cli 90 passed)
- `cargo clippy --locked --all-targets -- -D warnings`

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b34
Branch: b34-closer-role
Fingerprint: HEAD 7924c48dd1ae39d382cb25f4ae6eb7c4406186e0 diff dd8b5f91f577 untracked a9d9260afc3e
