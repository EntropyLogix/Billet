# Handoff: B286, round 03

## Summary

Round-02 changes D1 to D3 done. The talk frame says the past talk, role sessions are no longer written to `started`, README removal steps name `started`.

## Changes

- D1: `src/loop/navigate/talk.rs` frame first line is now `This is the past talk with the person.`; the frame unit test uses the same text.
- D2: `mark_start` in `src/loop/navigate/save.rs` does nothing in a role session (`BLT_LOOP_SUPERVISED=1`). Both callers (`start()` in `src/loop/navigate.rs`, `show_start_once()`) go through it. Registers were already gated by `role_session()`.
- D3: `loop/README.md` removal sentence names `talks/`, `sessions` and `started`.
- New test `loop_navigator_role_session_is_not_started_or_registered` in `tests/cli.rs`.

## Evidence

| Item | Evidence |
| --- | --- |
| D1 | `grep -rn "before this session" src tests loop` prints nothing; test `section_frame_says_how_to_read_the_past` pins the new text and passes. |
| D2 | New test runs `navigate`, `save`, `load --talk` with `CLAUDECODE=1`, `CLAUDE_CODE_SESSION_ID=role1`, `BLT_LOOP_SUPERVISED=1`, then `load --talk all` and `--talk all` as the person. It asserts no `started` file, `sessions` unchanged, no `-role1.md` in output or in `talks/`. Without the fix (guard removed) it fails: `cargo test --test cli loop_navigator_role_session` gives `FAILED` at the output assert (the talk list shows the role file). With the fix it passes. Case group: `start`, `show_start_once`, `save`, `load`, later `--talk all`: all in this test. |
| D3 | `loop/README.md` text read; the README/role checks in the full suite pass. |

## Contract notes

CA1 to CA4 were answered in the architecture round; no change in this round.

## Checks run

`cargo fmt`, `cargo clippy --all-targets -- -D warnings` (clean), `cargo test`: all pass (1047 passed in cli, 1 ignored as before).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b286
Branch: b286-let-the-navigator-s-talk-with-the-person-last-over-a-reset-and-a-compaction
Fingerprint: HEAD 21d59873a4d25748a48bea850df2528960290f3a diff 0e16ec17d0de untracked bf90d78929c1 (untracked `src/loop/navigate/talk.rs` is a new work file of this change)
