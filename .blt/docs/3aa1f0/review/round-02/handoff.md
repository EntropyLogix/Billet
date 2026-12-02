# Handoff: B56, round 02

## Summary

Fixes for D1 and D2 from round-01. Product code is not changed in this round. No contract point is changed.

## Changes

- D1: new test `forget_keeps_the_order_of_the_topics_after_the_removed_one` in tests/cli.rs:1657. It makes four topics (a, b, c, d), forgets the first one, and checks the exact `recall` list and the exact memory.md text.
- D2: README.md memory paragraph (lines 74-79) wrapped to at most 79 characters, same words. One break is chosen so that the phrase `larger than 2048 bytes` stays on one line, because the test `memory_documentation_describes_automatic_loading_and_size_warning` looks for it.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 test fails with `swap_remove` | In the worktree I changed src/commands.rs:3077 to `mem.entries.swap_remove(index);` and ran `cargo test --quiet --test cli forget_`: `forget_keeps_the_order_of_the_topics_after_the_removed_one` FAILED at the `assert_eq!` on `recall` (tests/cli.rs:1664), result `2 passed; 1 failed`. |
| D1 test passes with real code | I restored line 3077 to `mem.entries.remove(index);` (checked with `sed -n 3077p src/commands.rs`). Full suite: `162 passed; 0 failed`. |
| D2 line length | `awk 'NR>=74 && NR<=79 {print length}' README.md` prints 77 76 77 79 71 23. No value above 80. |
| D2 diff | `git diff main -- README.md`: the paragraph change has the `blt forget TOPIC` text and the wrap only; the other hunk adds `blt forget TOPIC` to the command list. |
| Gates | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --quiet`: all pass (exit 0, 162 tests in tests/cli.rs). |

## Checks run

- A first wrap broke `memory_documentation_describes_automatic_loading_and_size_warning` (the phrase `larger than 2048 bytes` was split across two lines). I moved the line break and ran the gates again; all pass.
- The `swap_remove` copy is undone; no scratch files are left.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b56
Branch: b56-add-blt-forget-to-remove-a-memory-topic
Fingerprint: HEAD 28154dd9407afa7746fe88d0f0f29693033aae16 diff e99c4ab2bfb3 untracked e69de29bb2d1
Change: 4a529f2f56166ee4754bf53e2b5668fa0155e34d
