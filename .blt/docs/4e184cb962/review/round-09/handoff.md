# Handoff: B158, round 09

## Summary

No code change. Round 08 D1 (a tag or branch named `MERGE_HEAD`, `REBASE_HEAD` or `CHERRY_PICK_HEAD`) is rejected by the person: the refusal is safe and a fix would move toward reading Git files. The code is the same as round 06 and round 08.

## Changes

- None. The worktree code and fingerprint are the same as round 06 and round 08.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 08 D1: no code change | The round 08 decision says the person rejected D1 and the developer makes no code change. `src/loop/accept.rs:224-274` is unchanged. `blt-loop fingerprint` gave `HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff db2986f8b1a0 untracked 625a4276ad74`, the same as round 06 and round 08. |
| D1: moved to B121 | `cd /config/workspace/Billet && blt show B121` shows the note from B158 round 06 lead-1 (2026-12-16 07:37:18 UTC). The person moved the nested repository case to B121. |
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

None. The symlink target point stays in B169. The nested repository point is in B121. Round 08 D1 is rejected by the person.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b158
Branch: b158-let-a-person-accept-a-round-with-blt-loop-accept
Fingerprint: HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff db2986f8b1a0 untracked 625a4276ad74
Change: 530d0cf9f528461d636b619ecac808d28eceb08c
Change base: ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a
Change tree: f76cb60340bb2d06bf35fa1ec87b4c7d68d65e01
