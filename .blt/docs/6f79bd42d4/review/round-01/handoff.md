# Handoff: B173, round 01

## Summary

Added `blt-loop navigate save [INSTRUCTION]` and `blt-loop navigate load [N]`. Save reads Claude Code or Codex session transcripts, writes a short navigator state text in the loop state folder, and prints its number and next step. Load lists saved texts and prints one as context. The navigator role text and `loop/README.md` describe the flow.

## Changes

- `src/loop/navigate/save.rs`: Claude Code and Codex transcript readers, background tasks, issue IDs from shell commands, task list, slash command exchanges, saved text rendering, state storage, save/list/load commands, refusals.
- `src/loop/navigate.rs`: dispatch `save` and `load`; usage text.
- `src/loop/text.rs`: internal usage forms for `navigate save` and `navigate load`.
- `loop/roles/navigator.md`: context-low rule with open thread, save, new session, load N, and INSTRUCTION.
- `loop/README.md` (`## Navigator`): both commands and saved text contents in Basic English with neutral example names.
- `tests/cli.rs`: contract tests; updated existing usage expectation.
- `tests/snapshots/loop/navigate/{start,place}/expected.json`, `tests/snapshots/usage.json`: updated role, usage and help snapshots.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Save/load Claude Code transcript; state in loop state folder, not repository or notes; same text from load; tool output absent; number and Next printed; list with date and instruction; wrong load number refused | `tests/cli.rs:42485` `loop_navigator_save_and_load_claude_session`: checks `tree_bytes_b23(&n.main)` unchanged, saved `1.txt` and `2.txt` under `XDG_STATE_HOME/blt-loop`, `load 1` output equals saved file bytes, errors absent, `SECRET_WRITE_OUTPUT` and `SECRET_SHELL_OUTPUT` absent, `/blt-loop navigate` followed by its own `slash reply`, `[in_progress] review the notes`, `load` list has both numbers/dates/instructions, `load 2` refused with `Next:`. |
| Save/load Codex transcript; file changes, shell issue IDs, task list, instruction; tool output absent | `tests/cli.rs:42649` `loop_navigator_save_and_load_codex_session`: small Codex transcript with `session_meta`, messages, `apply_patch`, `exec_command`, `update_plan`; asserts session ID, working folder, branch, `src/codex.rs`, `B34`, completed/in-progress plan steps, instruction, `load 1` equals saved bytes, secrets absent. |
| Background tasks: running listed, ended not; issue IDs from shell commands; last task list; slash command keeps own reply | `tests/cli.rs:42744` `loop_navigator_save_lists_background_tasks_task_state_and_slash_reply`: asserts `sleep 100` listed, ended `echo finished_bg` absent, `B77` listed, `[completed] first task` and `[in_progress] second task` listed, `/blt-loop navigate` followed by `slash reply`, `TOOL_OUTPUT_MARKER` absent. |
| Another agent refusal with exact message and `Next:`; list with no saved text; `load` unknown number refused | `tests/cli.rs:42862` `loop_navigator_save_refuses_other_agents_and_lists_none`: `ANTIGRAVITY_AGENT=1` gives `blt-loop: no session reader for agy; the state is in the open threads`, next line starts `Next:`, `load` prints `No saved navigator states.`, `load 1` and `load x` refused with `Next:`. |
| Navigator role text rule and README commands in Basic English with neutral example names | `tests/cli.rs:42373` `loop_navigator_role_text_and_docs`: checks `loop/roles/navigator.md:35-39` and `loop/README.md` `## Navigator` needles; `tests/cli.rs:20967` `loop_shows_people_only_the_usage_forms` checks backticked commands and usage forms. |
| Gates | `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked` and `cargo +1.89 test --quiet --locked` all pass. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: pass.
- `cargo test --quiet --locked`: 664 passed, 1 ignored (665 total).
- `cargo +1.89 test --quiet --locked`: 664 passed, 1 ignored (665 total).
- `cd /config/workspace/Billet-b173 && blt-loop fingerprint`: `HEAD 4f99d414ba652af7614a1daaf97772bbcdc07dc2 diff b76b21199056 untracked e69de29bb2d1` (no untracked warning).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b173
Branch: b173-add-blt-loop-navigate-save-and-load-to-carry-a-navigator-session-to-a-new-session
Fingerprint: HEAD 4f99d414ba652af7614a1daaf97772bbcdc07dc2 diff b76b21199056 untracked e69de29bb2d1
