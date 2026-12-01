# Handoff: B39, round 01

## Summary

Added the optional contract auditor for proposed issues and documented its report in the review loop.

## Changes

- `blt-crew audit ID` starts the contract auditor for proposed issues and keeps the existing lead and extra auditor flow for reviewed issues.
- Contract audits create or rewrite `contract-audit.md` from a dedicated template and expose design and architecture documents to the architect and designer.
- Proposal status shows the contract-audit report and verdict. After an architect note, its `Next:` line places the optional contract audit before approval.
- Updated `crew/README.md`, `crew/SKILL.md`, the contract-auditor role text, and the CLI tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract audit starts on a proposal and writes the report | `cargo test crew_review_loop -- --nocapture` passed. Assertions in `tests/cli.rs:7337-7347` cover the role, inputs, output path, and template. |
| Rerunning rewrites the report and keeps the lead audit flow | `cargo test crew_review_loop -- --nocapture` passed. Assertions in `tests/cli.rs:7349-7353` cover the existing report and `tests/cli.rs:7430-7770` cover reviewed-issue auditors. |
| Status and `Next:` expose the proposal report and optional step | `cargo test crew_review_loop -- --nocapture` passed. Assertions in `tests/cli.rs:7354-7362` cover the verdict and next command. |
| Documentation and role instructions describe the contract audit | `cargo test` passed, including `crew_has_no_subtask_rules` and the flow checks in `tests/cli.rs:7100-7240`. |
| All requested gates pass | `cargo fmt`, `cargo clippy -- -D warnings`, and `cargo test` completed successfully. |

## Checks run

`cargo fmt`

`cargo clippy -- -D warnings`

`cargo test`

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet
Branch: main
Fingerprint: HEAD f49d7ff7518b14b4063d7342c23bedaa178f473e diff 1406deadbcfc untracked d3fe7a8b22db
