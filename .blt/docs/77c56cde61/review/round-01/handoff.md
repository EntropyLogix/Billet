# Handoff: B230, round 01

## Summary

Both faults are already gone in `main` at `deca849` (fixed in B226 round 05,
commit `3f09d6b`). No production code changed. Kept the test for each point and
added the two contract checks they did not name: an old plain `roles` file, and
that a failed stage keeps the saved `run`.

## Changes

- `tests/cli.rs` (`loop_work_attach_uses_the_combined_run_without_the_roles_link`):
  after the combined-run check, turns the state into the old split form (plain
  `roles` file and plain `run` settings) and checks that `work` still attaches
  and keeps `dev codex`.
- `src/loop/session_state.rs` (`failed_link_stage_removes_the_earlier_temp_file`):
  writes a saved `run` before the failed link stage and checks that its bytes
  stay the same.
- No production code change: `src/loop/work.rs:323` already attaches by
  `roles_bytes()` (which reads the combined `run` first), and
  `src/loop/session_state.rs:582-588` already sends a symlink staging error to
  the shared cleanup path.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Change 1: `work` decides from `run`, not the `roles` link | Code: `src/loop/work.rs:323` uses `run.state().roles_bytes().is_ok()`; `src/loop/session_state.rs:783-792` reads the combined `run` before the `roles` file. Test: `tests/cli.rs:20334` `loop_work_attach_uses_the_combined_run_without_the_roles_link` removes the `roles` link after `work --role dev=b`; the next `work --role dev=a` prints `attached to the run started`, and `run` still has `dev codex m-b`. Mutant: change `work.rs:323` back to `run.state().roles_file.is_file()`; `cargo test --locked --quiet --test cli loop_work_attach_uses_the_combined_run_without_the_roles_link` fails with exit 101. |
| Change 1: old state with a plain `roles` file | Same test, `tests/cli.rs:20358-20367`: turns the saved state into the old split form (plain `roles` table, plain `run` settings) and checks `work --role dev=a` still attaches and the `roles` table still has `dev codex m-b`. Test passes. |
| Change 2: failed stage removes its temp files | Code: `src/loop/session_state.rs:576-596` stages all writes before publish and removes `writes[..staged]` temp files on error; the symlink arm at `582-588` sends remove and symlink errors to that path. Test: `src/loop/session_state.rs:1203` `failed_link_stage_removes_the_earlier_temp_file` puts a directory at `roles.loop-link`; `publish_writes` fails and `run.loop-tmp` is gone. Mutant: return early from the symlink `remove_file` error without the shared path; `cargo test --locked --quiet failed_link_stage_removes_the_earlier_temp_file` fails with exit 101 at `assertion failed: !first_temp.exists()`. |
| Change 2: the saved `run` does not change | Same unit test, `src/loop/session_state.rs:1207-1230`: writes `old run\n` to `run` before the failed publish and asserts the same bytes after. Test passes. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0.
- `git diff --check`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 + 80 + 887 (1 ignored) + 23 passed, 0 failed.
- `cargo +1.89 test --locked --quiet`: exit 0; the same counts, 0 failed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b230
Branch: b230-attach-a-work-restart-by-the-saved-run-and-clean-a-failed-roles-link
Fingerprint: HEAD deca849801018ae846e30fff3c510ba3a8f92ef6 diff beceb3e66df4 untracked e69de29bb2d1
Change: 73b1bcc45e35a4e32b0700b588c773cf29b85035
Change base: deca849801018ae846e30fff3c510ba3a8f92ef6
Change tree: 51f20d838bbc98e3475825dd49380f2d30fcb54b
