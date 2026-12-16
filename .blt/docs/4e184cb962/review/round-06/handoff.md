# Handoff: B158, round 06

## Summary

Fix round 05 D1. Refuse `accept` if Git cannot hash a full untracked path with LF.

## Changes

- Check the full path in the checked fingerprint. Do not use its hash in the fingerprint. Keep the old split, public output and exit code, and the symlink exception.
- Add a test that makes Git fail only on the full LF path, with no saved tree.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: real error with no saved tree | `tests/cli.rs:42516` checks exit 2, `Next:` and no change to the registry or Git state. Before the fix, the test got exit 0 and a new accepted round. |
| D1: old fingerprint and close | `tests/cli.rs:41894` checks the old hash and public exit 0. `accept` refuses the unchanged code, and `close` starts from the old handoff. |
| D1: readable LF path | `tests/cli.rs:41937` checks one warning, one `A "space\nname"` line and the public fingerprint in the next handoff. |
| A: refusals | `tests/cli.rs:41114`, `42239`, `42392`, `42450` and `42516` check exit 2, `Next:` and no file change. |
| A: first acceptance | `tests/cli.rs:41358` checks the decision, note, review status, report and close. |
| A: later acceptance | `tests/cli.rs:41403` and `41749` check the next round with and without a saved tree, A/M/D paths, the note, decision, status and report. `41672` and `41710` check close after a partial commit and symlink removal, with a lead decision and with `--no-audit`. |
| A: prior contract proof | `tests/cli.rs:41480` checks that the new handoff links to prior proof, keeps open notes and asks the lead to check the proof. |
| A and B: help and role text | `tests/loop_prompts/prompts.rs:389` and the snapshots check role text, flow and close refusal steps. `loop/SKILL.md` and `loop/README.md` name `accept`. |
| B: warnings | `tests/cli.rs:42124` and `42421` check clean and ignored paths, files and symlinks, escaping, the ten-line limit, stdout and exit code. |

## Contract notes

- Git rule: done. `src/loop/fingerprint.rs:132-165` gets the paths from Git and calls `git hash-object` on the full LF path. It does not read Git files.
- `lead-8`: done. `tests/cli.rs:41114` checks the refusal next step against `status` for both accepted verdicts. The closer verdict rule did not change.

## Checks run

- `cargo test --locked -q --test cli lf_`: 4 passed after the fix.
- `cargo fmt --all -- --check`, `cargo clippy --locked -q --all-targets -- -D warnings` and `git diff --check` passed.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: each had 594 passed and one ignored on Linux. No macOS or Windows run.

## Disputed

None. The symlink target point stays in B169.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b158
Branch: b158-let-a-person-accept-a-round-with-blt-loop-accept
Fingerprint: HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff db2986f8b1a0 untracked 625a4276ad74
