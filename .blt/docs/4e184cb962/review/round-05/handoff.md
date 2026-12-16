# Handoff: B158, round 05

## Summary

Fix D1 from round 04. Keep the old fingerprint for paths with LF.

## Changes

- Use the old hash input for public fingerprints and for checks in `accept` and `close`. Print one warning for the full path. Keep the full path in the `accept` change list.
- The old hash can miss edits to the contents of an untracked file with LF in its name. This round keeps that behavior so old handoffs still match.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: old stdout and exit code | A probe ran old `blt-loop fingerprint` and the new Rust build on the same worktree with `space\nname`. Both gave exit 0 and the same stdout. The new build gave one warning with the full path. `tests/cli.rs:41894` also checks the hash from the old input split. |
| D1: old handoff and later change list | `tests/cli.rs:41894` records the old fingerprint in an accepted handoff. `accept` refuses with no file change, and `close` starts at step 1 of 4. `tests/cli.rs:41937` checks one warning, one `A "space\nname"` change line, and the public fingerprint in the new handoff. |
| A: refusals | `tests/cli.rs:41114`, `42239`, `42392` and `42450` check the refusal paths, `Next:` and no file change. The test at `41114` also compares `Next:` with `status` for both accepted verdicts. |
| A: first acceptance | `tests/cli.rs:41358` checks the decision, note, review status, report and close. |
| A: later acceptance | `tests/cli.rs:41403` and `41749` check the new round with and without a saved tree, A/M/D paths, the note, decision, status and report. `tests/cli.rs:41672` and `41710` check close after a partial commit and symlink removal, with a lead decision and with `--no-audit`. |
| A: prior contract proof | `tests/cli.rs:41480` checks that the next handoff keeps prior proof and open notes, and the lead prompt asks for a check of that proof. |
| A and B: help and role text | `tests/loop_prompts/prompts.rs:389` and the snapshots check role text, flow and close refusal steps. `loop/SKILL.md` and `loop/README.md` name `accept`. |
| B: warnings | `tests/cli.rs:42124` and `42421` check clean and ignored paths, files and symlinks, escaping, the ten-line limit, stdout and exit code. |

## Contract notes

- Git rule: done. `src/loop/fingerprint.rs:132` gets the non-ignored paths from Git. No change to how `accept` and `close` ask Git for operation state and index data.
- `lead-8`: done. `tests/cli.rs:41114` checks the next step against `status` for both accepted verdicts. No change to the closer verdict rule.

## Checks run

- `cargo fmt --all -- --check`, `cargo clippy --locked -q --all-targets -- -D warnings` and `git diff --check` passed.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: each had 593 passed and one ignored on Linux. No macOS or Windows run.
- The three untracked paths in the final warnings are B158 source and test files. Keep them with the change.

## Disputed

None. The person moved the symlink target point to B169. This round does not change it.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b158
Branch: b158-let-a-person-accept-a-round-with-blt-loop-accept
Fingerprint: HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff ef830366758b untracked 625a4276ad74
