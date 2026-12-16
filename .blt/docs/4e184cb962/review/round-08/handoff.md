# Handoff: B158, round 08

## Summary

No code change. Round 06 lead-1 (untracked nested Git repository) is in B121. The code is the same as round 06.

## Changes

- None. The worktree code and fingerprint are the same as round 06.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: moved to B121 | `cd /config/workspace/Billet && blt show B121` shows the note from B158 round 06 lead-1 (2026-12-16 07:37:18 UTC). The person moved D1 to B121 (round 06 decision). |
| D1: no code change | `blt-loop fingerprint` gave `HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff db2986f8b1a0 untracked 625a4276ad74`, the same as round 06. |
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

- `cargo fmt --all -- --check`, `cargo clippy --locked -q --all-targets -- -D warnings` and `git diff --check` passed.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: each had 594 passed and one ignored on Linux. No macOS or Windows run.

## Disputed

None. The symlink target point stays in B169. D1 is in B121.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b158
Branch: b158-let-a-person-accept-a-round-with-blt-loop-accept
Fingerprint: HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff db2986f8b1a0 untracked 625a4276ad74
