# Handoff: B159, round 14

## Summary

New note files are created at their final path with create-new. They no
longer need hard links or a no-replace rename. The journal records each
new file the batch made, so undo removes only those files. Old journal
forms still recover.

## Changes

- `src/loop/navigate/batch.rs`: `Batch::apply` makes each new note file
  with `OpenOptions::create_new`, records the target in the journal before
  writing and syncing the file, and does not stage new files. The new
  9-field journal form stores `(new_writes, made)`. Rollback removes a new
  file only when `made` holds its path; cleanup removes no markers for this
  form.
- `src/loop/navigate/batch.rs`: `NewFiles` keeps the rollback and cleanup
  paths for old journals: old 9-field marker journals, old 8-field
  hard-link journals, and 5/7-field journals. The no-replace rename
  helpers are gone.
- `tests/cli/loop_navigator_fault.c`: the create-new open calls now use the
  pause and fail hooks for a target path. `BLT_TEST_NAV_NO_NOREPLACE`
  refuses `renameat2`.
- `tests/cli.rs`: the fresh 1.5.x and late-file tests set both
  `BLT_TEST_NAV_NO_LINKS` and `BLT_TEST_NAV_NO_NOREPLACE`. A new test
  recovers an old 9-field marked journal.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D2: create-new final path, no hard link or no-replace rename | `src/loop/navigate/batch.rs:1322` creates new files with `create_new`, records made at `:1402`, and removes only made files on rollback at `:1439`. No `hard_link`, `linkat`, `renameat2` or `rename_exclusive` calls remain in `src/loop/navigate*`. `tests/cli/loop_navigator_fault.c:100,118,136,154` intercept create-new pause and fail; `:181` refuses `renameat2` with `BLT_TEST_NAV_NO_NOREPLACE`, while ordinary `rename` stays active. |
| D2: fresh 1.5.x `decide`, `pause` and `remove thread` keep old IDs, text and dates | `tests/cli.rs:41845` runs all three edits with `BLT_TEST_NAV_NO_LINKS` and `BLT_TEST_NAV_NO_NOREPLACE` at `:41868`. It checks read-before-write makes no files, old decision ID and date, old done thread, new `.state.json`/`history.md`, and no leftover or journal files. |
| D2: late file at each new path | `tests/cli.rs:41670` covers `history.md` and `.state.json` with both refusals at `:41704`. It pauses at the create-new open, adds foreign bytes, resumes, and checks exit 2, no success text, the whole tree and no leftovers. |
| D2: late failure after history is published | `tests/cli.rs:41670` case `.state.json` with `fail=true` uses `BLT_TEST_NAV_FAIL_AFTER` set to `history.md`. It checks exit 2, no success text, history removed, the old tree and no leftovers. |
| D2: stopped write on a new path | `tests/cli.rs:41670` kill cases pause at `history.md` and `.state.json`, with and without a foreign late file. Two reads recover, the tree matches the expected tree, and no journal or leftover file remains. |
| D2: old journal recovery | `tests/cli.rs:41781` builds an old 9-field marked journal with markers and staged files, then checks recovery removes the batch's `history.md`, keeps the foreign `.state.json`, and leaves no leftovers. `tests/cli.rs:41670` still converts the active journal to the old 8-field hard-link form and checks recovery. Old 5/7-field parsing stays in `src/loop/navigate/batch.rs:591`. |
| Round 11 and round 12 checks | `tests/cli.rs:41670` and `tests/cli.rs:41845` keep the round 11 late-file, failure, stop and legacy checks and the round 12 fresh 1.5.x checks. |
| README gates | `cargo fmt --all -- --check`, `git diff --check`, `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`, `cargo test --offline --locked --quiet` and `cargo +1.89 test --offline --locked --quiet` all exited 0. |

## Contract notes

None listed in the role header. D2 is a change in the current contract
scope; no contract update. D1 is rejected by the person and no code was
changed for it.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check` and `git diff --check`:
  exit 0.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`:
  exit 0.
- `cargo test --offline --locked --quiet` and
  `cargo +1.89 test --offline --locked --quiet`: exit 0, all test targets
  passed, 1 ignored. After the last test-only edit, the navigator CLI tests
  all passed.
- `cargo check --offline --locked --quiet --target x86_64-pc-windows-msvc`
  and the same check for `aarch64-pc-windows-msvc`: exit 0. Windows was
  not linked or run. macOS and Linux musl were not checked locally.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 0ab95c5f550b untracked 5cb30ebff89b
