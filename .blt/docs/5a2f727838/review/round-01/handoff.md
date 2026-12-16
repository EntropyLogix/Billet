# Handoff: B179, round 01

## Summary

Added `blt-loop navigate commit`, the `navigator_commit` loop file setting (`on`/`off`, default `off`), automatic commits after each notes edit when it is `on`, skip with `Not committed: REASON` during merge, rebase or cherry-pick, and the config warning for notes inside the project repository. Updated the navigator and configurator role texts, README and snapshots.

## Changes

- `src/loop/navigate/commit.rs` (new): finds changed notes paths, detects merge/rebase/cherry-pick, builds a message from edits since the last commit (or `Record N navigator edits` for more than 8), stages only notes paths and runs `git commit --only -- PATHS`.
- `src/loop/navigate.rs`, `src/loop/navigate/edits.rs`, `src/loop/text.rs`: `navigate commit` command and usage; start line `Commit notes: on|off`; automatic commit after edits and `remove` when on; `remove` still avoids Git when off.
- `src/loop/config.rs`: loop file key `navigator_commit` with `on`/`off` validation; config output line `Commit notes:`; warning when the notes are inside the project repository.
- `loop/roles/navigator.md`, `loop/roles/config.md`, `loop/README.md`: Basic English text for the new command, setting, skip rule, warning and role behavior.
- `tests/cli.rs`, `tests/snapshots/`: tests for the contract and updated snapshots.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `navigate commit` after two edits makes one commit with only notes files and names both edits | `tests/cli.rs:42250` `loop_navigator_commit_records_notes_edits`: after `topic api` and `decide api "Keep v1"`, output and commit subject are `Add topic api; Record decision 1 in api`; all committed paths start `.navigator/`; one commit added. |
| Notes inside the project repository leave another staged and another changed file alone | `tests/cli.rs:42293` `loop_navigator_commit_keeps_other_changes`: `staged.txt` stays `A`, `code.txt` stays ` M`, staged blob is `staged\n`, commit contains only `.navigator/` paths. |
| Setting on commits each edit and prints no `Not committed` | `tests/cli.rs:42330` `loop_navigator_commit_setting_commits_each_edit`: `make`, `topic`, `decide`, `open`, `remove` each add one commit with clean notes status and exact edit-only output; start shows `Commit notes: on`. |
| Rebase skip prints `Not committed: REASON` and makes no commit | `tests/cli.rs:42384` `loop_navigator_commit_skips_during_rebase`: edit output ends `Not committed: rebase in progress`, `HEAD` unchanged, edit stays in working tree, `navigate commit` also skips. |
| No changes exits 0 and makes no commit | `tests/cli.rs:42250`: second `navigate commit` prints `No changes to commit` and commit count stays unchanged. |
| Many edits use a short count | `tests/cli.rs:42432` `loop_navigator_commit_names_many_edits_with_a_count`: ten decisions give `Committed: Record 10 navigator edits`. |
| Config setting, warning and validation | `tests/cli.rs:42452` `loop_navigator_config_shows_commit_setting_and_warns_for_project_notes`: default `Commit notes: off`; warning only for notes inside project repo; `on` shown; invalid value reports `navigator_commit: unknown value "yes"; use "off" or "on"`; role text contains `navigator_commit` and `current branch`. |
| Navigator and configurator role text, README, snapshots | `tests/cli.rs:42507` `loop_navigator_role_text_and_docs`; `cargo test --locked` passes `tests/loop_prompts.rs` including `prompts::all_prompt_sources_have_snapshot_output`. |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked`: passed, 666 passed, 1 ignored (14 lib, 47 unit, 582 CLI, 23 prompt snapshots; 0 failed).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b179
Branch: b179-commit-navigator-notes-with-blt-loop-navigate-commit
Fingerprint: HEAD ff328a999ebca7c431507fa80d17c232eea8d1e9 diff a7231cd5c09c untracked 9e50a8bfccc8
