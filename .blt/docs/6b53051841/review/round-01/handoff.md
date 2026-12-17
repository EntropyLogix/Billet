# Handoff: B174, round 01

## Summary

Added an agy session reader to `blt-loop navigate save`. It reads the agy
transcript under the app data directory and saves the same navigator state
text as Claude Code and Codex: session ID, working folder, branch, changed
files, issue IDs from shell commands, running background tasks, last task
list, recent exchanges without tool output, and INSTRUCTION.

## Changes

- `src/loop/navigate/save.rs`: `find_agy` and `collect_agy` find
  `brain/<conversation-id>/.system_generated/logs/transcript.jsonl` (or
  `transcript_full.jsonl`) under `ANTIGRAVITY_APP_DATA_DIR` or
  `~/.gemini/antigravity-cli`; `parse_agy` reads `USER_INPUT`,
  `PLANNER_RESPONSE`, tool calls (`edit_file`, `write_file`,
  `write_to_file`, `replace_file_content`, `run_command`, `update_steps`,
  `manage_task`), background task start/end text, and `SYSTEM_MESSAGE`
  `finished`/`cancelled`/status lines; `save_state` accepts `agy`, uses
  `ANTIGRAVITY_CONVERSATION_ID`, and falls back to the transcript directory
  ID.
- `loop/README.md`: the Navigator section names Antigravity (`agy`) and its
  transcript path.
- `tests/cli.rs`: `loop_navigator_save_and_load_agy_session` covers the agy
  reader, background tasks, task list, slash command reply, file changes,
  issue IDs, and absence of tool output; the other-agent refusal test uses
  `opencode`; `loop_command_at` removes `ANTIGRAVITY_APP_DATA_DIR` for
  hermetic tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Agy transcript reader: save, then load gives the same text; tool output is not in it | `tests/cli.rs:45455` `loop_navigator_save_and_load_agy_session`: writes a small agy `transcript.jsonl` under `brain/a1/.system_generated/logs/`; verifies `load 1` equals the saved file, `Session ID: a1`, working folder, branch, files `src/agy.rs` and `lib/other.rs`, issue ID `B34`, running background `sleep 100` present and ended `echo done` absent, task list `[completed] check the notes` and `[in_progress] write the notes`, `/blt-loop navigate` with reply `agy reply`, and `SECRET_AGY_OUTPUT`, `SECRET_AGY_METADATA` and `secret-bg-output` absent; project tree unchanged. |
| Other-agent refusal still refuses with `Next:`; load list and bad numbers still work | `tests/cli.rs:45700` `loop_navigator_save_refuses_other_agents_and_lists_none`: `OPENCODE=1` gives `blt-loop: no session reader for opencode; the state is in the open threads` with a `Next:` line; `load` prints `No saved navigator states.`; `load 1` and `load x` are refused with `Next:`. |
| Missing session ID and empty transcript still refuse and write nothing | Existing `tests/cli.rs:45731` `loop_navigator_save_refuses_missing_session_id_transcript` and `tests/cli.rs:45855` `loop_navigator_save_refuses_empty_transcript` pass in the full suite. |
| Real agy transcript probe (read-only, temporary project/state) | Ran `blt-loop navigate save "check real transcript"` and `load 1` with `ANTIGRAVITY_APP_DATA_DIR=/config/.gemini/antigravity-cli` and `ANTIGRAVITY_CONVERSATION_ID=f9a181a7-c88e-4380-bb75-9a5e4ce5657d`; output had the session ID, issue `B571`, last five `[done]` task steps, last exchange and no tool output. Also probed a `transcript_full.jsonl` fixture without a conversation ID: saved session ID `b2`, `B56`, `[done] step one`, and no tool output. |
| README documents the agy reader | `loop/README.md:686-699` names Claude Code, Codex or Antigravity (`agy`) and the transcript path `$ANTIGRAVITY_APP_DATA_DIR/brain/ID/.system_generated/logs/transcript.jsonl` (or `~/.gemini/antigravity-cli/...`). |
| Gates | `cargo fmt --all -- --check` pass; `cargo clippy --quiet --locked --all-targets -- -D warnings` pass; `cargo test --quiet --locked` 716 passed, 1 ignored (717 total); `cargo +1.89 test --quiet --locked` 716 passed, 1 ignored (717 total). |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: pass.
- `cargo test --quiet --locked`: 716 passed, 1 ignored (717 total).
- `cargo +1.89 test --quiet --locked`: 716 passed, 1 ignored (717 total).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b174
Branch: b174-read-agy-sessions-in-blt-loop-navigate-save
Fingerprint: HEAD 473ed1dc807b7183a028f6142441152c9b81c999 diff a4ad98081a08 untracked e69de29bb2d1
Change: f5776915b32ce089a9644a45658657f990f98fee
Change base: 473ed1dc807b7183a028f6142441152c9b81c999
Change tree: 0d2071ef694254d7563d0f1d01ac45ca6bdc783d
