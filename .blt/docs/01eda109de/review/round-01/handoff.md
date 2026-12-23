# Handoff: B282, round 01

## Summary

Checked all agent texts changed since `v1.5.5` against the Basic English rule, applied points 2 and 3 in `loop/roles/navigator.md` and `loop/README.md`, fixed Basic English, jargon, consistency and clarity issues across 10 files, updated matching tests and 6 snapshots, and passed all README gates on stable and Rust 1.89 plus Windows clippy.

## Changes

| File | Old | New | Reason |
| --- | --- | --- | --- |
| `loop/roles/navigator.md` | `A refusal records \`false\` so it is not offered again.` | `` `--no` records `false` so it is not offered again. `` | One meaning and same word: `refusal` means a `blt-loop:` command refusal elsewhere; `--no` names what writes `false` in fewer words. |
| `loop/roles/navigator.md` | `When talk is set to ask, ask before using \`{{LOOP}} navigate say TEXT\`;` | ``When `talk` is `ask`, ask before using `{{LOOP}} navigate say TEXT`;`` | Shorter (`set to` removed, also true for default `ask`); backticks separate setting value `ask` from verb `ask`. |
| `loop/roles/navigator.md` | `Do not greet the person again or repeat the start report.` | `The talk goes on: you decide what to tell the person.` | Contract point 2. |
| `loop/roles/navigator.md` | `Each line lists its agents in the order the engine tries them, with \`--profile\` and \`--role\` applied. Each entry shows the program; it adds the model and effort when set (for example \`claude (m-big, high)\`).` | `Each line lists its entries in the order the engine tries them, with \`--profile\` and \`--role\` applied. Each entry shows the agent, with model and effort when set (for example \`claude (m-big, high)\`).` | Same word for the same thing (`entry` and `agent` instead of `agents` / `entry` / one-off `program`); shorter (`, with` instead of `; it adds the`). |
| `loop/roles/supervisor.md` | `Each line lists its agents in the order the engine tries them, with \`--profile\` and \`--role\` applied. Each entry shows the program; it adds the model and effort when set (for example \`claude (m-big, high)\`).` | `Each line lists its entries in the order the engine tries them, with \`--profile\` and \`--role\` applied. Each entry shows the agent, with model and effort when set (for example \`claude (m-big, high)\`).` | Same word for the same thing (`entry` and `agent` instead of `agents` / `entry` / one-off `program`); shorter (`, with` instead of `; it adds the`). |
| `loop/README.md` | `After a compaction, the navigator runs \`blt-loop navigate\` again before other work, reads its output and the decisions that the work needs, does not greet again or repeat the start report, and puts this rule in the compaction summary when it helps to write one.` | `After a compaction, the navigator runs \`blt-loop navigate\` again before other work, reads its output and the decisions that the work needs, and puts this rule in the compaction summary when it helps to write one. The talk goes on: the navigator decides what to tell the person.` | Contract point 3 (matches point 2; `this rule` stays unambiguously tied to starting `blt-loop navigate` again). |
| `loop/README.md` | `Set it below the cache time of your model.` | `Set it below the cache time of your model so the cache stays warm and the next call does not pay for the whole context again.` | Contract point 3 (explains why `--wake` stays below the model's cache time). |
| `src/loop/text.rs` | `one run; --wait waits in the background until a reason to return, --wake sets the minutes (default 50) or off` | `one run; --wait waits until there is a reason to return; --wake sets the minutes (default 50) or off` | One meaning (`--wait` blocks rather than backgrounding itself); clearer grammar and `;` separator matching the other options; shorter. |
| `src/loop/accept.rs` | `the changes needed stop of {} already has a queued answer: {}.` | `the changes needed stop of {} already has an answer: {}.` | Basic English (`queued` is jargon used nowhere else in messages); shorter, same meaning. |
| `src/loop/engine.rs` (2 lines: `wait_work`, `wait_cruise_issue`) | `waits for the driver to handle the session state` | `waits for the next step` | Basic English and same word as `src/loop/cruise.rs` (`waits for the next step`); removes internal `driver` jargon and 4 extra words. |
| `src/loop/navigate.rs` | `shared notes are not configured.` | `shared notes are not set.` | Basic English and same word as `Shared notes: not set` in the same file and `Shared notes: off (not set)` in `config.rs`; shorter. |
| `src/loop/navigate/channel.rs` | `the channel file {} has a malformed record ({reason}).` | `the channel file {} has a bad record ({reason}).` | Basic English (`bad` matches `bad record name`, `bad data`, `bad round` across `src/loop/`); shorter. |
| `src/loop/navigate/channel.rs` | `Next: inspect or repair {} (one JSON object per line with seq, sender, project, time and text)` | `Next: check or fix {} (one JSON object per line with seq, sender, project, time and text)` | Basic English (`check` and `fix` match other `Next:` lines in `src/loop/`); shorter. |
| `src/loop/navigate/channel.rs` | `seq is missing or not a positive integer` | `seq is missing or not a whole number from 1` | Basic English and same word as `config.rs`, `work.rs`, `cruise.rs` (`whole number from 1` instead of `positive integer`). |
| `src/loop/navigate/channel.rs` | `seq is not strictly increasing` | `seq is not greater than the last` | Basic English (`strictly increasing` is math jargon; one clear meaning). |
| `src/loop/navigate/channel.rs` | `channel sequence overflow.` | `channel message number is at its limit.` | Basic English (`sequence overflow` is jargon; matches `Message N sent`). |
| `src/loop/navigate/edits.rs` (3 `mkdir_p` errors) | `cannot make destination topics` / `cannot make destination chapter` / `cannot make destination brainstorm` | `cannot make <path>.` (using `self.show(...)`) | Basic English (removes `destination`) and same error form as `edits.rs` and `brainstorm.rs` (`cannot make <path>.`). |
| `src/store/review_write.rs` | `acceptance journal: {} has text that is not the original decision; a person fixes it, then runs a write command` | `acceptance journal: {} does not match the old decision; a person fixes it, then runs a write command` | Basic English (`old` instead of `original`), shorter, and matches `does not match` in the same file. |

Files checked with no change:

- Changed since `v1.5.5` with agent text checked and kept as is: `loop/SKILL.md`, `loop/roles/closer.md`, `src/loop/answer.rs`, `src/loop/config.rs`, `src/loop/cruise.rs`, `src/loop/engine/driver.rs`, `src/loop/help.rs`, `src/loop/navigate/batch.rs`, `src/loop/navigate/brainstorm.rs`, `src/loop/navigate/views.rs`, `src/loop/session.rs`, `src/loop/session_state.rs`.
- Changed since `v1.5.5` in `src/` with no agent-facing text change: `src/clock.rs`, `src/hold.rs`, `src/loop/close_lock.rs`, `src/loop/navigate/model.rs`, `src/loop/session/worker.rs`, `src/loop/status.rs`, `src/loop/usage.rs`, `src/loop/usage/zones.rs`, `src/store.rs`, `src/text.rs`.
- Unchanged since `v1.5.5` (`git diff v1.5.5 HEAD` empty): `loop/templates/*.md`, `src/instructions.rs`, and all other `loop/roles/*.md`.

Tests and snapshots updated for the changed texts: `tests/cli.rs`, `tests/snapshots/usage.json`, `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/loop/navigate/start/expected.json`, `tests/snapshots/loop/work/profile/expected.json`, `tests/snapshots/loop/work/run/expected.json`, `tests/snapshots/loop/work/skill-paths/expected.json`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Scope check (`git diff v1.5.5 HEAD`) | `git diff v1.5.5 HEAD --name-only -- loop/ src/` listed 32 files (10 changed, 22 checked with no change); `git diff v1.5.5 HEAD -- loop/templates/ src/instructions.rs` returned empty output. |
| Point 1: Basic English check of changed agent texts | Table above lists every changed text with old, new, and reason; `tests/cli.rs:63698` (`loop_accept_changes_needed_refuses_queued_answer`), `tests/cli.rs:80165` (`loop_navigator_shared_setup_refusal_config_and_compatibility`), `tests/cli.rs:83296-83313` (`loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`), `tests/cli.rs:83491` (`loop_navigator_cruise_reads_shared_channel_and_wakes`), and `tests/loop_prompts.rs` (`loop_prompts`, `prompts::all_prompt_sources_have_snapshot_output`, `rust_version_warning_skips_failed_and_internal_checks`) all pass. |
| Point 2: `loop/roles/navigator.md` `After a compaction` replacement | `tests/cli.rs:57347` and `tests/cli.rs:57473` (`loop_navigator_role_text_and_docs`), plus `tests/snapshots/loop/navigate/place/expected.json` and `tests/snapshots/loop/navigate/start/expected.json` via `cargo test --locked --test loop_prompts`. |
| Point 3: `loop/README.md` compaction and `--wake` sentences, no other change in README | `tests/cli.rs:57604-57605` (`loop_navigator_role_text_and_docs`); `git diff -- loop/README.md` shows only those two hunks. |
| Tests, snapshots, and README gates pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`, `cargo test --locked --quiet` (1169 passed, 0 failed, 1 ignored; `cli` 91.19s, `loop_prompts` 32.30s), `cargo +1.89 test --locked --quiet` (1169 passed, 0 failed, 1 ignored; `cli` 88.99s, `loop_prompts` 32.00s). |

## Contract notes

None.

## Checks run

- `cd /config/workspace/Billet-b282 && cargo fmt --all -- --check` -> exit 0
- `cd /config/workspace/Billet-b282 && cargo clippy --locked --all-targets -- -D warnings` -> exit 0
- `cd /config/workspace/Billet-b282 && cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` -> exit 0
- `cd /config/workspace/Billet-b282 && cargo test --locked --quiet` -> exit 0 (14 + 117 + 1015 + 23 = 1169 passed, 0 failed, 1 ignored; `cli` 91.19s, `loop_prompts` 32.30s)
- `cd /config/workspace/Billet-b282 && cargo +1.89 test --locked --quiet` -> exit 0 (14 + 117 + 1015 + 23 = 1169 passed, 0 failed, 1 ignored; `cli` 88.99s, `loop_prompts` 32.00s)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b282
Branch: b282-check-the-agent-texts-changed-since-1-5-5-against-the-basic-english-rule
Fingerprint: HEAD 61b2c6975f8092d119e9d9fdb2e9a93601b63416 diff 75097ef12782 untracked e69de29bb2d1
