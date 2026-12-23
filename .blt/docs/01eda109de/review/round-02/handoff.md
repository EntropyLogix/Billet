# Handoff: B282, round 02

## Summary

Rebased the worktree on `main` (`546a519`), completed D1–D4 from round 01 (contract point 4 in `loop/roles/navigator.md`, replaced `notebook` in all 10 refusal sites with `project notes` / `shared notes`, fixed `seq` 0 error in `src/loop/navigate/channel.rs`, changed `talk is set to ask.` to `talk is ask.`), updated tests and snapshots, and passed all README gates on stable and Rust 1.89 plus Windows clippy.

## Changes

| File | Old | New | Reason |
| --- | --- | --- | --- |
| `loop/roles/navigator.md` | `A refusal records \`false\` so it is not offered again.` | `` `--no` records `false` so it is not offered again. `` | One meaning and same word: `refusal` means a `blt-loop:` command refusal elsewhere; `--no` names what writes `false` in fewer words. |
| `loop/roles/navigator.md` | `When talk is set to ask, ask before using \`{{LOOP}} navigate say TEXT\`;` | ``When `talk` is `ask`, ask before using `{{LOOP}} navigate say TEXT`;`` | Shorter (`set to` removed, also true for default `ask`); backticks separate setting value `ask` from verb `ask`. |
| `loop/roles/navigator.md` | `Do not greet the person again or repeat the start report.` | `The talk goes on: you decide what to tell the person.` | Contract point 2. |
| `loop/roles/navigator.md` | `...when IDs are added to a running run. The loop file may hold named agents in \`supervisor.agents\`; \`--role\` takes those names for a role... prints one \`Changed:\` line for it; \`--role\` keeps the other roles, \`--profile\` starts again with that profile and only the \`--role\` options of the same command.` | ``...when IDs are added to a running run. `--profile` gives the agents of all roles; `--role` changes only the roles it names. The loop file may hold named agents in `supervisor.agents`; `--role` takes those names for a role... prints one `Changed:` line for it; `--profile` starts again with that profile and only the `--role` options of the same command.`` | Contract point 4 (D1): states `--profile` and `--role` once before `--role` details and removes the repeated `` `--role` keeps the other roles``. |
| `loop/roles/navigator.md` | `Each line lists its agents in the order the engine tries them, with \`--profile\` and \`--role\` applied. Each entry shows the program; it adds the model and effort when set (for example \`claude (m-big, high)\`).` | `Each line lists its entries in the order the engine tries them, with \`--profile\` and \`--role\` applied. Each entry shows the agent, with model and effort when set (for example \`claude (m-big, high)\`).` | Same word for the same thing (`entry` and `agent` instead of `agents` / `entry` / one-off `program`); shorter (`, with` instead of `; it adds the`). |
| `loop/roles/supervisor.md` | `Each line lists its agents in the order the engine tries them, with \`--profile\` and \`--role\` applied. Each entry shows the program; it adds the model and effort when set (for example \`claude (m-big, high)\`).` | `Each line lists its entries in the order the engine tries them, with \`--profile\` and \`--role\` applied. Each entry shows the agent, with model and effort when set (for example \`claude (m-big, high)\`).` | Same word for the same thing (`entry` and `agent` instead of `agents` / `entry` / one-off `program`); shorter (`, with` instead of `; it adds the`). |
| `loop/README.md` | `After a compaction, the navigator runs \`blt-loop navigate\` again before other work, reads its output and the decisions that the work needs, does not greet again or repeat the start report, and puts this rule in the compaction summary when it helps to write one.` | `After a compaction, the navigator runs \`blt-loop navigate\` again before other work, reads its output and the decisions that the work needs, and puts this rule in the compaction summary when it helps to write one. The talk goes on: the navigator decides what to tell the person.` | Contract point 3 (matches point 2; `this rule` stays tied to starting `blt-loop navigate` again). |
| `loop/README.md` | `Set it below the cache time of your model.` | `Set it below the cache time of your model so the cache stays warm and the next call does not pay for the whole context again.` | Contract point 3 (says why `--wake` stays below the model's cache time). |
| `src/loop/text.rs` | `one run; --wait waits in the background until a reason to return, --wake sets the minutes (default 50) or off` | `one run; --wait waits until there is a reason to return; --wake sets the minutes (default 50) or off` | One meaning (`--wait` blocks rather than backgrounding itself); clearer grammar and `;` separator matching the other options; shorter. |
| `src/loop/accept.rs` | `the changes needed stop of {} already has a queued answer: {}.` | `the changes needed stop of {} already has an answer: {}.` | Basic English (`queued` is jargon used nowhere else in messages); shorter, same meaning. |
| `src/loop/engine.rs` (2 lines: `wait_work`, `wait_cruise_issue`) | `waits for the driver to handle the session state` | `waits for the next step` | Basic English and same word as `src/loop/cruise.rs` (`waits for the next step`); removes internal `driver` jargon and 4 extra words. |
| `src/loop/navigate.rs` | `cannot rename chapter across notebooks` | `cannot rename chapter between project notes and shared notes.` | D2: uses the docs' words (`project notes`, `shared notes`) instead of `notebooks`; same meaning. |
| `src/loop/navigate.rs` | `cannot move decision across notebooks` | `cannot move decision between project notes and shared notes.` | D2: uses the docs' words (`project notes`, `shared notes`) instead of `notebooks`; same meaning. |
| `src/loop/navigate.rs` | `cannot move thread across notebooks` | `cannot move thread between project notes and shared notes.` | D2: uses the docs' words (`project notes`, `shared notes`) instead of `notebooks`; same meaning. |
| `src/loop/navigate.rs` | `shared notes are not configured.` | `shared notes are not set.` | Basic English and same word as `Shared notes: not set` in the same file and `Shared notes: off (not set)` in `config.rs`; shorter. |
| `src/loop/navigate.rs` | `talk is set to ask.` | `talk is ask.` | D4: true also when `talk` is not set in the loop file; matches ``When `talk` is `ask` `` in `loop/roles/navigator.md`; shorter. |
| `src/loop/navigate/channel.rs` | `the channel file {} has a malformed record ({reason}).` | `the channel file {} has a bad record ({reason}).` | Basic English (`bad` matches `bad record name`, `bad data`, `bad round` across `src/loop/`); shorter. |
| `src/loop/navigate/channel.rs` | `Next: inspect or repair {} (one JSON object per line with seq, sender, project, time and text)` | `Next: check or fix {} (one JSON object per line with seq, sender, project, time and text)` | Basic English (`check` and `fix` match other `Next:` lines in `src/loop/`); shorter. |
| `src/loop/navigate/channel.rs` | `seq is missing or not a positive integer` (only non-u64; `seq == 0` fell into `seq is not strictly increasing`) | `seq is missing or not a whole number from 1` (now also for `seq == 0`) | Basic English (`whole number from 1` matches `config.rs`, `work.rs`, `cruise.rs`) and D3: `seq` 0 is rejected here so it is true on the first line too. |
| `src/loop/navigate/channel.rs` | `seq is not strictly increasing` | `seq is not greater than the last` (only when `seq >= 1` and `seq <= last_seq`, so only after a record) | Basic English (`strictly increasing` is math jargon) and D3: shown only when a last record exists. |
| `src/loop/navigate/channel.rs` | `channel sequence overflow.` | `channel message number is at its limit.` | Basic English (`sequence overflow` is jargon; matches `Message N sent`). |
| `src/loop/navigate/edits.rs` (3 lines: `check_decision_chains`) | `cannot move with cross-notebook decision chain` | `cannot move: a decision chain would link project notes and shared notes.` | D2: Basic English using the docs' words (`project notes`, `shared notes`) instead of `cross-notebook`; same meaning. |
| `src/loop/navigate/edits.rs` (4 lines: `move_cross_topic`, `move_cross_chapter`) | `cannot move with cross-notebook thread link` | `cannot move: a thread would link project notes and shared notes.` | D2: Basic English using the docs' words (`project notes`, `shared notes`) instead of `cross-notebook`; same meaning. |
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
| Rebase on current `main` (`0a558de`, `546a519`) | `git log --oneline -3` in `/config/workspace/Billet-b282` shows `HEAD` at `546a519` (`main`); `tests/cli.rs` cleanly merged both commits' hunks and all tests pass. |
| Scope check (`git diff v1.5.5 HEAD`) | `git diff v1.5.5 HEAD --name-only -- loop/ src/` lists 32 files (10 changed, 22 checked with no change); `git diff v1.5.5 HEAD -- loop/templates/ src/instructions.rs` is empty. |
| Point 1: Basic English check of changed agent texts | Table above lists every changed text with old, new, and reason; `tests/cli.rs:63757` (`loop_accept_changes_needed_refuses_queued_answer`), `tests/cli.rs:80217` (`loop_navigator_shared_setup_refusal_config_and_compatibility`), `tests/cli.rs:83350-83415` (`loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`), and `cargo test --locked --test loop_prompts` (23 passed) all pass. |
| Point 2: `loop/roles/navigator.md` `After a compaction` replacement | `tests/cli.rs:57372` and `tests/cli.rs:57515` (`loop_navigator_role_text_and_docs`), plus `tests/snapshots/loop/navigate/place/expected.json` and `tests/snapshots/loop/navigate/start/expected.json` via `cargo test --locked --test loop_prompts`. |
| Point 3: `loop/README.md` compaction and `--wake` sentences, no other change in README | `tests/cli.rs:57663-57664` (`loop_navigator_role_text_and_docs`); `git diff -- loop/README.md` has only those two hunks. |
| Point 4 / D1: `loop/roles/navigator.md` `cruise` point | Case group: role file text and rendered `blt-loop navigate` output / snapshots. Covered by `tests/cli.rs:57375-57389` (`flat_role`: new sentence before `` `--role` takes those names for a role``, `` `--role` keeps the other roles`` absent, updated `Changed:` sentence present), `tests/cli.rs:57518-57532` (`flat_nav`: same checks), and `tests/snapshots/loop/navigate/place/expected.json` + `tests/snapshots/loop/navigate/start/expected.json` via `cargo test --locked --test loop_prompts` (23 passed). |
| D2: replace `notebook` in refusals with `project notes` / `shared notes` | Case group: all 10 refusal sites across `src/loop/navigate.rs` (`:307`, `:354`, `:370`: rename chapter, move decision, move thread) and `src/loop/navigate/edits.rs` (`:148`, `:157`, `:177`: decision chain; `:1859`, `:1870`, `:2115`, `:2129`: thread link). `grep -rn notebook src/ \| grep '"'` returns only JSON key `"notebook_path"` in `src/loop/navigate/save.rs:655` and separator args to internal `notebook_label` in `edits.rs` (no message text). Covered by `tests/cli.rs:82314-82324` (`loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes`) and `tests/cli.rs:82584`, `:82598`, `:82610`, `:82618`, `:82799` (`loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover`). |
| D3 (fault fix): true text for `seq` 0; `seq is not greater than the last` only after a record | Case group: `parse_line` `seq` validation in `src/loop/navigate/channel.rs:169-178` (`seq` 0 on first/only line, `seq` 0 after a valid record, negative `seq`, repeated `seq` after a valid record). Failure before fix: `cargo test --locked --test cli loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit -- --exact` failed with `panicked at tests/cli.rs:83324:5: blt-loop: the channel file .../shared-chan/channel.jsonl has a bad record (seq is not greater than the last).` After fix: `tests/cli.rs:83353-83409` (`loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`) passes for `seq` 0 only line, `seq` 0 after a good line, `seq` -1, and repeated `seq` 1 (still asserts `seq is not greater than the last`), all with exit 2, `bad record`, and `Next: check or fix`. |
| D4: `talk is ask.` also when `talk` is not set | Case group: `navigate say TEXT` without `--allow` when `talk` is unset (default `ask`) and when `talk` is explicitly `ask` (`src/loop/navigate.rs:1803-1808`). Covered by `tests/cli.rs:80349-80364` (`loop_navigator_shared_setup_refusal_config_and_compatibility`), asserting `talk is ask.` and `Next: blt-loop navigate say --allow` for both unset and explicit `ask`. |
| README gates pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`, `cargo test --locked --quiet`, and `cargo +1.89 test --locked --quiet` all exited 0 (1169 passed, 0 failed, 1 ignored). |

## Contract notes

None.

## Checks run

- `cd /config/workspace/Billet-b282 && cargo test --locked --test cli loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit -- --exact` (before D3 fix) -> exit 101 (failed at `seq` 0 test with `has a bad record (seq is not greater than the last)`)
- `cd /config/workspace/Billet-b282 && cargo fmt --all -- --check` -> exit 0
- `cd /config/workspace/Billet-b282 && cargo clippy --locked --all-targets -- -D warnings` -> exit 0
- `cd /config/workspace/Billet-b282 && cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` -> exit 0
- `cd /config/workspace/Billet-b282 && cargo test --locked --quiet` -> exit 0 (14 + 117 + 1015 + 23 = 1169 passed, 0 failed, 1 ignored; `cli` 87.04s, `loop_prompts` 29.96s)
- `cd /config/workspace/Billet-b282 && cargo +1.89 test --locked --quiet` -> exit 0 (14 + 117 + 1015 + 23 = 1169 passed, 0 failed, 1 ignored; `cli` 88.92s, `loop_prompts` 28.04s)
- `cd /config/workspace/Billet-b282 && grep -rn notebook src/ | grep '"'` -> no message text (only `"notebook_path"` JSON key in `save.rs:655` and separator args to internal `notebook_label` in `edits.rs`)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b282
Branch: b282-check-the-agent-texts-changed-since-1-5-5-against-the-basic-english-rule
Fingerprint: HEAD 546a5199959261110bb9c8069823bfa324d91a0a diff b4426618bb49 untracked e69de29bb2d1
Change: a9b464d90dbdfe6c7a3528b162dd51fd5d211cfa
Change base: 546a5199959261110bb9c8069823bfa324d91a0a
Change tree: fe4e34bbe0a8e1e1cef8a97afb29f487ec783c92
