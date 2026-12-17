# Handoff: B137, round 01

## Summary

`blt-loop session wait` now signals the person with a terminal bell and a
desktop notification where the system has one when it returns a question.
`blt-loop status` with no ID lists the issues whose loop waits for the
person, with the question file.

## Changes

- `src/loop/signal.rs`: write the terminal bell (`\x07`) to stderr and start
  the desktop notification command: `notify-send` on Unix other than macOS,
  `osascript` on macOS, when the command is on PATH.
- `src/loop/session.rs`: return the question path from `session_report` and
  signal each new question returned by `session wait`.
- `src/loop/session_state.rs`: expose `question_pending` and add
  `waiting_questions`: sessions of the current root that are not running and
  have an unanswered question, sorted by issue ID and question path.
- `src/loop/status.rs`: change `blt-loop status` to take `[ID [ROUND]]`;
  with no ID print the waiting loops with their question files, or
  `No loop waits for the person.`.
- `src/loop/text.rs`, `loop/README.md`, `loop/SKILL.md`: document the new
  `status` form, the list, and the signal.
- `tests/cli.rs`: add tests for the waiting list and the signal command;
  update the `status` usage checks.
- `tests/snapshots/usage.json`,
  `tests/snapshots/loop/flow/forms/expected.json`,
  `tests/snapshots/loop/session/worker/expected.json`: update the usage,
  flow and worker snapshot outputs.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `session wait` gives a terminal bell and a desktop notification when it returns a question | `src/loop/session.rs:1299` calls `crate::signal::question`; `src/loop/signal.rs:48` writes `\x07` to stderr and starts `notify-send` (Unix other than macOS) or `osascript` (macOS) only when it is on PATH. `tests/cli.rs:18201` `loop_session_wait_signals_a_question` asserts the question line, stderr `\x07`, the exact notifier arguments, and no bell or notification for an ended wait. |
| `blt-loop status` with no ID lists the waiting loops with the question file | `src/loop/status.rs:1187` `list_waiting`; `src/loop/session_state.rs:526` `waiting_questions`; `src/loop/session_state.rs:497` `question_pending`. `tests/cli.rs:18161` `loop_status_lists_the_loops_that_wait_for_the_person` asserts `No loop waits for the person.` with none, two issue lines with their question files, and removal after the answer. `tests/cli.rs:8897` checks the empty list. |
| Usage and docs name the new `status` form and the signal | `src/loop/text.rs:39`; `tests/cli.rs:9614` asserts the usage refusal; `tests/snapshots/usage.json` holds the full usage; `loop/README.md:43` and `loop/README.md:315`; `loop/SKILL.md:3` and `loop/SKILL.md:4`. |
| Tests cover the list of waiting loops and the signal command | `tests/cli.rs:18161` and `tests/cli.rs:18201`; snapshot `tests/snapshots/loop/session/worker/expected.json` checks stderr `\x07`; `cargo test --locked` passed. |
| README gates | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` and `cargo +1.89 test --locked` all passed; counts under Checks run. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet`: passed (14, 60, 630 passed and 1 ignored, 23; 727 passed, 1 ignored).
- `cargo +1.89 test --locked --quiet`: passed (14, 60, 630 passed and 1 ignored, 23).

## Disputed

Designer is not reviewed and the person sees a change. I asked if the
designer goes first, but this run is non-interactive and the question was
cancelled, so I went on from the contract. Assumptions: each waiting list
line is `ID: question for the person in FILE`; an empty list prints
`No loop waits for the person.`; on Linux the notification title is
`blt-loop` and its body is `ID: question for the person in FILE`.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b137
Branch: b137-tell-the-person-when-a-loop-waits-for-them
Fingerprint: HEAD b40e8b5d7b90a9b5c8ec27372187df9a3d219dd6 diff 484e02ac6324 untracked ba4dcd8ef96c
