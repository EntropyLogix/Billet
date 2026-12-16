# Handoff: B158, round 02

## Summary

Fix D1 through D8 from round 01. Keep the contract unchanged.

## Changes

- Check the full accepted change from the saved base after a fast-forward.
- Save the issue and review files with a journal. A retry can finish the save without adding a second round or note.
- Check Git results, unresolved paths, submodule edits, the handoff fields, and extra audits before accepting.
- Show untracked names without losing path bytes. Ask Git for its index, operation state, and untracked paths.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| A: refusals | `tests/cli.rs:41070` checks exit 2, `Next:`, and no file change for bad reasons or status, missing handoff, bad verdict, no decision without `--no-audit`, running audit sessions, bad worktree, and the same fingerprint. `tests/cli.rs:41883` checks Git operation refusals. |
| A: no decision | `tests/cli.rs:41302` checks the decision text, note, review status, close step, and closed issue. |
| A: change after acceptance | `tests/cli.rs:41347` checks the full audit message when no tree is saved, new round, note, status, and report. `tests/cli.rs:41615` checks A/M/D from a saved tree and the new decision. |
| A: partial closer commit | `tests/cli.rs:41538` and `tests/cli.rs:41576` check the refusal and `Next:`, removal of `node_modules` from the change, and close with the real commit on main. One uses a lead decision; the other uses `--no-audit`. |
| A and B: help and role text | `tests/loop_prompts/prompts.rs:389` passes with the changed prompts. Updated snapshots cover the close refusal steps, flow, and usage. `loop/SKILL.md` and `loop/README.md` name the command and limit it to a person. |
| B: warnings | `tests/cli.rs:41768` checks no warning for clean or ignored paths, warnings for a file and a symlink, the ten-line limit, and the old stdout and exit result. |
| D1 | `tests/cli.rs:41981` checks `close --finish` after a fast-forward with three accepted commits on main. A different final commit is refused, and the issue stays in review. |
| D2 | `tests/cli.rs:42211` stops the process before the issue write and fails a sync after rename in both cases. A retry saves one note and only the intended round. A second save error still leaves the journal and does not report a clean refusal. |
| D3 | `tests/cli.rs:42094` makes `git diff --binary` fail. `accept` exits 2 with `Next:` and no change; public `fingerprint` keeps its old stdout and exit code. |
| D4 | `tests/cli.rs:41883` uses a real `git cherry-pick --no-commit` conflict; Git shows unresolved paths, and the refusal leaves the index and registry unchanged. |
| D5 | `tests/cli.rs:41941` checks refusal for tracked and untracked edits in a submodule, then checks `M sub` after a commit inside it. |
| D6 | `tests/cli.rs:41070` checks refusal for an empty handoff or missing code fields without adding a decision or note. `tests/cli.rs:41302` checks a valid handoff. |
| D7 | `tests/cli.rs:42036` starts `audit --extra` by hand, sees it in progress in `status`, then checks refusal with no file change. |
| D8 | `tests/cli.rs:42065` checks two names that differ only in an invalid UTF-8 byte. Each warning names one path; stdout and exit are unchanged. |

## Contract notes

- 2026-12-16 Git rule: done for B158. Warnings use `git ls-files --others --exclude-standard`. Acceptance asks Git for operation state and index entries; it does not read Git files. The warning and real operation tests above pass.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked -q --all-targets -- -D warnings`: passed.
- `cargo test --locked -q`: 586 passed, none failed, one ignored.
- `cargo +1.89 test --locked -q`: 586 passed, none failed, one ignored.
- `git diff --check`: passed.

## Disputed

- `lead-8` still needs the person's choice. For an unchanged round with `accepted with notes`, `accept` still points to `blt-loop close ID` as the contract says. `close` still requires `accepted`. No contract change was approved.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b158
Branch: b158-let-a-person-accept-a-round-with-blt-loop-accept
Fingerprint: HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff f826e0247cb6 untracked 7546d61fb213
