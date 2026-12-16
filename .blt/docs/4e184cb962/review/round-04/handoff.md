# Handoff: B158, round 04

## Summary

Fix D1 from round 03. Keep contract note evidence when `accept` starts a later round.

## Changes

- Copy the prior handoff's `Contract notes` and link to its evidence. Do not fill in missing notes or change their status.
- Tell the lead to check whether the change affects old proof and to keep notes with no proof open. Keep the audit scope and verdict rules.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: keep proof and open notes | `tests/cli.rs:41480` saves a tree for an accepted round with a P3 note and proof. The next handoff lists only `M code.txt`, keeps the note and links to its proof. It keeps the note with no proof as `not done` and does not add a missing note. The lead prompt lists all three IDs and asks for a check of prior proof. |
| A: refusals | `tests/cli.rs:41114`, `42199` and `42352` check the reason, status, decision, worktree, Git state and running audit. Refusals give `Next:` and leave files alone. `tests/cli.rs:41334` checks the same `Next:` as `status` for both accepted verdicts. |
| A: first acceptance | `tests/cli.rs:41358` checks the decision, note, review status and close. |
| A: later acceptance | `tests/cli.rs:41403` and `41749` check the new round with and without a saved tree, A/M/D paths, the note, decision, `status` and `report`. `tests/cli.rs:41672` and `41710` check close after a partial commit and symlink removal, with a lead decision and with `--no-audit`. |
| A and B: help and role text | `tests/loop_prompts/prompts.rs:389` and the prompt snapshots cover the role text, flow and close refusal steps. `loop/SKILL.md` and `loop/README.md` name `accept`. |
| B: warnings | `tests/cli.rs:42084` and `42381` check clean and ignored paths, untracked files and symlinks, path names, the ten-line limit, and stdout and exit code. |

## Contract notes

- Git rule: done. `fingerprint` asks Git for untracked paths. `accept` and `close` ask Git for operation state and index data. No change to those checks in round 04.
- `lead-8`: done. `tests/cli.rs:41334` checks the next step against `status` for both accepted verdicts. No change to the closer verdict rule.

## Checks run

- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: each had 592 passed and one ignored, before the last wording change.
- After the wording change: `cargo fmt --all -- --check`, `cargo clippy --locked -q --all-targets -- -D warnings` and `git diff --check` passed. All 22 prompt tests, the lead prompt limit test and the D1 test passed.
- Tests ran on Linux. No macOS or Windows run.

## Disputed

None. The person moved the symlink target point to B169; round 04 does not change it.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b158
Branch: b158-let-a-person-accept-a-round-with-blt-loop-accept
Fingerprint: HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff c75887ac69d9 untracked 625a4276ad74
