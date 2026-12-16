# Handoff: B158, round 03

## Summary

Fix D1 through D6 from round 02. Keep the contract and closer verdict rules unchanged.

## Changes

- Keep the index flags when saving the code tree, so Git skips the same local edits in the handoff and in the commit.
- For the same fingerprint, give the next step from `status`.
- Keep paths out of the Git operation check. Use full NUL-ended paths in `fingerprint`.
- Use the registry that `status` uses. On retry, finish only a pending acceptance for the named issue.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:41734` checks the saved tree before `accept`, only `M new.txt` in the next handoff, and the real closer commit with the hidden edit still in the worktree. Close ends with the visible edit on main and without the hidden edit. |
| D2 | `tests/cli.rs:41334` checks both verdicts against the `Next:` line from `status`. Each refusal exits 2 and leaves the files alone. |
| D3 | `tests/cli.rs:41805` accepts a staged file named `You are currently rebasing.txt`. `tests/cli.rs:42121` still refuses real Git operations and unresolved paths. |
| D4 | `tests/cli.rs:41816` checks one warning and one added path for a name with LF. A file edit changes the public fingerprint, and the new handoff has that fingerprint. `tests/cli.rs:42332` still checks refusal on Git failure and the public fallback. |
| D5 | `tests/cli.rs:41859` runs `status` and `accept` in a linked worktree with LF at the end of the main checkout name. One decision and one note go to the main registry, and the branch copy stays the same. |
| D6 | `tests/cli.rs:42449` stops the save of one issue, then checks that refusal for another issue leaves the full registry unchanged, with and without `BLT_DIR`. Retry saves one note and does not make a new round. |
| A: refusals | `tests/cli.rs:41114`, `tests/cli.rs:42121` and `tests/cli.rs:42274` check status, reason, handoff, verdict, audit in progress, worktree and Git checks. |
| A: first acceptance | `tests/cli.rs:41358` checks the decision, note, review status and close. |
| A: later acceptance | `tests/cli.rs:41403` and `tests/cli.rs:41671` check a new round with and without a saved tree, A/M/D paths, the note, decision, `status` and `report`. `tests/cli.rs:41594` and `tests/cli.rs:41632` check close after a partial commit and symlink removal, with a lead decision and with `--no-audit`. `tests/cli.rs:42219` checks close with three accepted commits on main and refusal for a different final commit. |
| A and B: help and role text | `tests/loop_prompts/prompts.rs:389` and the prompt snapshots cover the role text, flow and close refusal steps. `loop/SKILL.md` and `loop/README.md` name the command. |
| B: warnings | `tests/cli.rs:42006` and `tests/cli.rs:42303` check clean and ignored paths, untracked files and symlinks, name bytes, the ten-line limit, and public stdout and exit code. |

## Contract notes

- 2026-12-16 Git rule: done. `fingerprint` asks Git for untracked paths. `accept` and `close` ask Git for operation state and index data. They do not read Git files for these checks.
- 2026-12-16 `lead-8`: done. D2 checks the next step for both verdicts. The closer verdict rule did not change.

## Checks run

- `cargo fmt --all -- --check`, `cargo clippy --locked -q --all-targets -- -D warnings` and `git diff --check`: passed after the last edit.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: 591 passed, one ignored, before the last small changes.
- `cargo test --locked -q --test cli loop_accept`: 16 passed after the last edit. `cargo test --locked -q --test cli loop_fingerprint`: 2 passed.
- Tests ran on Linux. No macOS or Windows run.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b158
Branch: b158-let-a-person-accept-a-round-with-blt-loop-accept
Fingerprint: HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff 11f89cd89e2a untracked fe28f14bee15
