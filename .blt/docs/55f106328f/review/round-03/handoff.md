# Handoff: B298, round 03

## Summary

D3 fixed: the invalid-JSON case of the config snapshot now has `Write dirs: none (not set)`. D1 and D2 were already done in round 02.

## Changes

- `tests/snapshots/loop/config/json-encoding/expected.json`: one line added in call 3.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D3 (point 7, full suite) | `cargo test --test loop_prompts` failed before (call 2 lacked the line); after the edit `cargo test` passes: 1100 + 189 + 23 + 14 tests ok. |

## Contract notes

## Checks run

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`: all pass.

## Disputed

None.

## Unrelated problems recorded

None. The untracked `src/loop/write_dirs.rs` is new code of this change; the closer adds it.

Worktree: /config/workspace/Billet-b298
Branch: b298-let-a-project-give-its-roles-more-directories-to-write-to
Fingerprint: HEAD fa38d30e8fbeeacb4229839f18f33db5f24c458b diff 2a9b2e1a146b untracked bfadb158f1d9
