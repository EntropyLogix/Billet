# Handoff: B179, round 02

## Summary

Fixed finding D1 from round 01 so a failed `git add` or `git commit` in the notes commit restores the Git index entries of the notes paths and prints Git's reason after `Not committed:`. Added failure tests for pre-commit hooks, `index.lock`, pre-staged notes, and an unborn branch.

## Changes

- `src/loop/navigate/commit.rs`: added `index_snapshot`, `repo_top`, `git_update_index`, `restore_index`, and `fail_with_restore` to save and restore the index entries of changed notes paths when `git add` or `git commit` fails; added `clean_line`, `extract_reason`, and `git_reason` to report Git's failure reason (from stderr, stdout, or exit status) after `Not committed:`.
- `tests/cli.rs`: added `loop_navigator_commit_hook_failure_restores_index_and_reports_reason` and `loop_navigator_commit_failure_preserves_prestaged_notes_and_unborn_branch`.
- Kept round 01 changes in `src/loop/navigate.rs`, `src/loop/navigate/edits.rs`, `src/loop/config.rs`, `src/loop/text.rs`, `loop/roles/navigator.md`, `loop/roles/config.md`, `loop/README.md`, `tests/cli.rs`, and `tests/snapshots/`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: failed `git add` or `git commit` leaves index as before and prints Git's reason after `Not committed:` | `tests/cli.rs:42452` `loop_navigator_commit_hook_failure_restores_index_and_reports_reason`: failing hook prints `Not committed: blocked by pre-commit hook`; silent failing hook prints `Not committed: git commit exited with status 1`; `index.lock` prints `Not committed:` with `index.lock`; `.navigator/index.md` stays ` M`, `.navigator/topics/hk.md` stays `??`, `staged.txt` stays `A` (`staged\n`), `code.txt` stays ` M`; later `navigate commit` prints `Committed: Add topic hk` and commits only `.navigator/`. |
| D1: pre-staged notes and unborn branch keep index intact on failure | `tests/cli.rs:42530` `loop_navigator_commit_failure_preserves_prestaged_notes_and_unborn_branch`: pre-staged `.navigator/topics/api.md` stays `MM` with staged blob unchanged after hook failure and commits on the next `navigate commit`; unborn repo `../unborn-repo/notes` keeps `other.txt` staged (`A`), `notes/index.md` untracked (`??`), and commits only notes on the next `navigate commit`. |
| `navigate commit` after two edits makes one commit with only notes files and names both edits | `tests/cli.rs:42250` `loop_navigator_commit_records_notes_edits`; also verified `No changes to commit` on second call. |
| Notes inside the project repository leave another staged and another changed file alone | `tests/cli.rs:42293` `loop_navigator_commit_keeps_other_changes`. |
| Setting on commits each edit and prints no `Not committed` | `tests/cli.rs:42330` `loop_navigator_commit_setting_commits_each_edit`. |
| Rebase skip prints `Not committed: REASON` and makes no commit | `tests/cli.rs:42384` `loop_navigator_commit_skips_during_rebase`. |
| Many edits use a short count | `tests/cli.rs:42432` `loop_navigator_commit_names_many_edits_with_a_count`. |
| Config setting, warning and validation | `tests/cli.rs:42590` `loop_navigator_config_shows_commit_setting_and_warns_for_project_notes`. |
| Navigator and configurator role text, README, snapshots | `tests/cli.rs:42645` `loop_navigator_role_text_and_docs`; `cargo test --locked -q` passes prompt snapshot suite (23 passed). |

## Contract notes

None.

## Checks run

- `cargo test --locked --test cli loop_navigator_commit`: passed, 7 passed, 0 failed.
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked -q`: passed, 668 passed, 1 ignored (14 + 47 + 584 (1 ignored) + 23; 0 failed).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b179
Branch: b179-commit-navigator-notes-with-blt-loop-navigate-commit
Fingerprint: HEAD ff328a999ebca7c431507fa80d17c232eea8d1e9 diff 2b1a3bcabdbd untracked 351f38152aab
Change: 27c133902f1d976454835417b5ea3f05953a6a68
Change base: ff328a999ebca7c431507fa80d17c232eea8d1e9
Change tree: 33ababfbcbee9536922437047e752885d363cb41
