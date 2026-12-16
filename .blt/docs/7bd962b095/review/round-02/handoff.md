# Handoff: B149, round 02

## Summary

The supervisor end summary (`blt-loop report ID`) and the closer print `Proposals added:` with the proposals created after the loop started, or `none`. The closer commits the proposal files with the issue files. Older proposals are not listed or committed.

## Changes

- `src/loop/proposals.rs` (new, untracked work file): scan `.blt/open/*.md` for `status: proposed` proposals whose `created_at` is not before the loop start (run `started`, else issue `created_at`); format IDs and pass file paths to the closer.
- `src/loop/config.rs`: expose the issue prefix.
- `src/loop/issue.rs`: read the issue `created_at`.
- `src/loop/work.rs`: print `Proposals added:` in the supervisor header.
- `src/loop/report.rs`: print `Proposals added:` at the end of the supervisor run summary.
- `src/loop/close.rs`: print `Proposals added:` in the closer header and finish output; commit the proposal files with the issue files.
- `src/loop/session.rs`, `src/loop/session/worker.rs`: reverted the round-01 change (D4).
- `src/loop/session_state.rs`: test fixture field for the new `Issue` field.
- `loop/README.md`: describe the added proposals line in the supervisor and report sections.
- `tests/cli.rs`: tests for the supervisor end output, older proposal filtering, and closer commit; report expectations updated.
- `tests/snapshots/loop/{work,close}/*/expected.json`: expect the new line.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 supervisor prints proposals at the end, after roles ran | `tests/cli.rs:11531` `loop_work_lists_proposals_added_by_roles`: starts `work` (`Proposals added: none`), a dev session adds a proposal during the run, `blt-loop report ID` (the supervisor end output shown by supervisor step 6) contains `Proposals added: <proposal>`. Code: `src/loop/report.rs:896`. |
| D1 header at start kept | `tests/cli.rs:11535` asserts `\nProposals added: none\n` in the `work` header; `src/loop/work.rs:406`. |
| D2 only proposals created after loop start | `tests/cli.rs:19407` `loop_closer_commits_and_lists_added_proposals`: old uncommitted proposal has `created_at: 2000-01-01T00:00:00Z`; new proposal is printed in `close` and `close --finish`, its file is in `HEAD`, old file stays untracked; `show`/`finish` contain only the new ID. Code: `src/loop/proposals.rs:76`, `:85`. |
| D3 rebase on main | `git log HEAD..main --oneline` is empty (HEAD `dc784cf` = main). Conflicts in `tests/snapshots/loop/close/{branch,branch-gates,main,main-gates}/expected.json` resolved with main changes and `Proposals added: none`. |
| D4 session_report change undone | `git diff main -- src/loop/session.rs src/loop/session/worker.rs` is empty; `loop_closer_session_waits_and_commits_on_end` passes. |
| Closer prints and commits proposals | `tests/cli.rs:19407`; `src/loop/close.rs:1466`, `:1492`, `:1882`; snapshot expectations updated. |
| Report summary includes the line, `none` without proposals | `tests/cli.rs:27791` `loop_report_matches_the_design_of_a_run`; `report_success_text` at `tests/cli.rs:27766` ends with `Proposals added: none`. |
| Gates pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`: 14 + 48 + 568 + 22 passed, 1 ignored, 0 failed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked`: pass (14 + 48 + 568 + 22 passed, 1 ignored, 0 failed).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b149
Branch: b149-list-and-commit-the-proposals-that-a-loop-added
Fingerprint: HEAD dc784cf31febe867638a46aea889da66c19fdeef diff 1a94d3ca63b2 untracked 39fc51850ec1
Change: f8d50d6b2277952ebce1ed019586a9e3c7e929d8
Change base: dc784cf31febe867638a46aea889da66c19fdeef
Change tree: fb6def1921f8b0064d50a606b63467e2adee9ec7
