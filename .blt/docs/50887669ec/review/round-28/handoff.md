# Handoff: B129, round 28

## Summary

Stage 7: fixed D1 of round 27. Stage 8 did not start.

## Changes

- With `skip_git_internal`, the snapshot keeps `loop-close-*` entries
  and all their contents in `.git` and `.git/worktrees/<name>/`.
  It still skips Git's own files as before.
- The regression test checks the exact delta for a left folder and its
  files in both places. No recipe or `expected.json` changed this round.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (P3, G1) | `tests/loop_golden/sandbox.rs:345-363` uses the first path part under each Git folder to keep the full `loop-close-*` tree. `tests/loop_golden.rs:1601-1667` checks both folders, their contents and the branch ref; Git logs, `ORIG_HEAD`, the worktree `refs` folder and index stay out. |
| D1 mutant (QA) | In a scratch copy with a separate Cargo target, the new test with the old filter failed the delta check: all five new folder and file entries were missing. The test passed with the fix. |
| Done when 2, 4 and 10 | Both full test runs passed. On Linux `loop_goldens` ran all close and dev cases on the shell and with the hand-off. No expected output changed, so no case needed to be recorded again. No new written case. |
| Q3 and QB | The base is accepted stage 6 commit `3ed030c`. Only the snapshot filter and its test changed this round. Round 26 D1-D4 were accepted in the round 27 decision. No commit, push, CI run or install from the branch. |
| Later stages | Not verified: later commands and prompts, package and install, shell removal, and full macOS and Windows replay. |

## Contract notes

No `Contract notes:` line was printed. The note of 2026-12-11 05:08:03
leaves CI to the navigator after the stage commit.

## Checks run

- `cargo fmt --check`: passed.
- `cargo clippy --locked -q --all-targets -- -D warnings`: passed.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: passed; each ran 442 CLI tests and 24 golden target tests.
- `cargo clippy --locked -q --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`: passed.
- `git diff --check`: passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 3ed030cb21f02c0a3786304b3933c7a80c530538 diff 5e308700bd4e untracked 2ec49c425779
