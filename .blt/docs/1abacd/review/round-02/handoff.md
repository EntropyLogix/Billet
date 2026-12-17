# Handoff: B103, round 02

## Summary

Fixes round-01 D1: the supervised prompt has one meaning for the last message.
A result goes in the one-line last message; a question that needs an answer
goes in the question file.

## Changes

- `loop/roles/supervised.md:17-18`: replaces `"Tell the person" means: write it in your last message.` with a rule that sends a result to the one-line last message and a question that needs an answer to the question file.
- `tests/cli.rs:13724-13730`: `loop_sessions_run_the_agents` checks the new bullet in the supervised prompt text.
- `tests/snapshots/loop/session/launch-prompts/expected.json` and `tests/snapshots/loop/session/git-failure-after-start/expected.json`: updated the `supervised` prompt text.
- `loop/roles/supervised-role.md` stays untracked as in round 01 because the person did not ask for a commit; it is included in the fingerprint as `untracked 6e4b1089e8b9`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: prompt has one meaning for the last message | `loop/roles/supervised.md:14-18`: the last message is one line in English with no summary; "Tell the person" sends a result to that line and a question that needs an answer to the question file (`{{DOCUMENT}}`, defined at lines 7-9). `tests/cli.rs:13724-13730` asserts the new bullet; `cargo test --locked --test cli loop_sessions_run_the_agents` passed (1 passed). |
| D1: snapshots contain the new prompt | Updated `tests/snapshots/loop/session/launch-prompts/expected.json` (11 prompt copies) and `tests/snapshots/loop/session/git-failure-after-start/expected.json` (1 prompt copy); `cargo test --locked --test loop_prompts` passed (23 passed), including `prompts::all_prompt_sources_have_snapshot_output`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked` passed: 716 passed, 1 ignored, 0 failed.
- `cargo +1.89 test --locked` passed: 716 passed, 1 ignored, 0 failed.
- `cargo test --locked --test cli loop_sessions_run_the_agents` passed: 1 passed.
- `cargo test --locked --test loop_prompts` passed: 23 passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b103
Branch: b103-make-role-sessions-end-with-one-short-line
Fingerprint: HEAD 473ed1dc807b7183a028f6142441152c9b81c999 diff 23cd0a11feb8 untracked 6e4b1089e8b9
Change: a14204399697bc55e11a4552b515748dbdb1232b
Change base: 473ed1dc807b7183a028f6142441152c9b81c999
Change tree: 5c2d3403b9cb00d43775bb3f6bc40885019fc253
