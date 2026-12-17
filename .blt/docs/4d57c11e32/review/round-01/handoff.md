# Handoff: B190, round 01

## Summary

One background engine in Rust runs the loop for one issue from the state of the
issue. `work` and cruise call the same step function. Cruise runs up to N
issues at the same time and closes one issue at a time with a project close
lock. Stops have one block form, `blt-loop answer` answers non-question stops,
and the old `tmp/night/*.sh` logic is replaced.

## Changes

- New `src/loop/engine.rs` and `src/loop/engine/driver.rs`: state files, stop
  and answer files, append-only events, driver loop, restart and task takeover,
  scheduler, usage limit and retry, close lock use, report and end lines.
- New `src/loop/close_lock.rs`: project close lock record with free rules for
  runs, by hand and archives.
- New `src/loop/answer.rs`: `blt-loop answer ID ANSWER [KEY=VALUE...] --reason TEXT`.
- New `src/loop/usage.rs`: usage limit classifier moved from `cruise.rs`.
- `work.rs`: starts the driver, prints the `Stops:` line and the new supervisor
  text, keeps the old legacy run checks for manual runs, refuses an issue held
  by cruise.
- `cruise.rs`: front end for run, add, wait, issues table, `Next:`, ended run
  read, `navigate cruise stop`.
- `session.rs`: engine role start with entry metadata, `session start` refusal
  for engine runs, `session wait` for work events, question stop removal on
  `session answer`, serialized `prepare_dev` worktree creation.
- `status.rs`, `review_role.rs`, `session_state.rs`: preparation note with
  auditors, both signers, first `: ` part only, `not asked`, stop block at
  `status ID`.
- `config.rs`: profile key `parallel` check and `config --show`.
- `close.rs`: close by hand takes the lock, waits, frees on finish.
- `loop/roles/supervisor.md`, `loop/roles/navigator.md`, `loop/README.md`,
  `loop/SKILL.md`, `text.rs` and `navigate.rs`: new commands and texts.
- Tests in `tests/cli.rs`, and snapshots for role texts, work header, close
  lock files and usage.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| One step function, both modes, same Step/Stop lines except `changes needed` | `tests/cli.rs:56567` `loop_modes_same_steps_and_stops` runs both modes for `preparation`, `auditors`, `not_ready`, `question`, `contract_by_hand`, `contract_audit_limit`, `fingerprint`, `failed`, `no_agent_left`, `usage_limit_next`, `round_limit`, `accepted_closed`, and asserts the named `changes needed` difference (`Stop` in cruise, next `dev` started in work). |
| Background driver, restart, takeover of running session, no second session | `tests/cli.rs:55783` `loop_engine_restart_takes_over_running_session` kills the driver while dev runs in work and cruise, calls wait, sees one dev session and the run ends. |
| `work ID` header `Stops:`, changes needed starts rework, round limit stops | `tests/cli.rs:55927` `loop_engine_work_round_limit_changes_needed_and_stop`; `tests/cli.rs:54739` preparation test; work snapshots pass. |
| `navigate cruise` run, add, wait, options refused, issues table, ended read, usage | `tests/cli.rs:56083` `loop_engine_cruise_add_options_and_ended_read`; `tests/cli.rs:55549` `loop_engine_cruise_parallel_and_stop`; old cruise tests `loop_cruise_*` updated. |
| `--parallel N`, profile `parallel`, config show, stop command, stop of one issue does not stop others | `tests/cli.rs:56135` `loop_engine_parallel_profile_key_and_config_show`; `tests/cli.rs:55549` parallel test and worktree existence; `tests/cli.rs:55627` `loop_engine_stop_of_one_issue_does_not_stop_others`; `tests/cli.rs:56692` named stop. |
| Preparation and auditors stops, note forms, first `: ` only, last signer counts | `tests/cli.rs:54739`; `tests/cli.rs:54972`; `tests/cli.rs:56662`; unit test `src/loop/status.rs:1480` `preparation_choices_read_only_the_text_before_the_reason`. |
| `blt-loop answer` success, notes, T4/T5 refusals, bad keys, run gone | `tests/cli.rs:54739`; `tests/cli.rs:55927`; `tests/cli.rs:56692`; `tests/cli.rs:56822`; `tests/cli.rs:55197`. |
| States `not ready`, `again`, no already-claimed note | `tests/cli.rs:55106` proposed, deferred, claimed by bob, blocked; `tests/cli.rs:55197` approve then `again`. |
| Contract audit roles, contract by hand, limit, one-more-audit, designer and architect fixes | `tests/cli.rs:55390`; `tests/cli.rs:56854`; `tests/cli.rs:13259`-equivalent `loop_cruise_stops_before_designer_architect_or_contract_audit`. |
| Extra auditors all at once, then lead; auditors answer copies choices | `tests/cli.rs:55473` barrier makes both extra sessions wait for each other before reports and lead; `tests/cli.rs:54739` auditors stop answer form. |
| Usage limit next agent, retry after exit code, failed, no agent left | `tests/cli.rs:55239` `loop_engine_retries_and_failed_stop`; `tests/cli.rs:56567` scenarios `usage_limit_next`, `failed`, `no_agent_left`; old `loop_cruise_uses_the_next_agent_after_a_usage_limit` and `loop_cruise_stops_when_all_agents_are_limited` pass. |
| Fingerprint stop and `again` | `tests/cli.rs:55318` changes worktree, stops, restores and closes; `tests/cli.rs:56567` fingerprint equality. |
| Role question stop and `session answer` resume | `tests/cli.rs:55684`; `tests/cli.rs:56567` question equality. |
| `status ID` at stop prints the block and `Next:` answer; work wait prints block | `tests/cli.rs:54739` checks status stop block and Next; `tests/cli.rs:55927`; `tests/cli.rs:55684`; `src/loop/engine.rs:850` wait block. |
| Close lock by hand waits, prints line once, timeout refusal with Next, free when issue leaves close step | `tests/cli.rs:56224` `loop_close_lock_by_hand_waits_and_times_out`. |
| Close lock freed by `--finish` | `tests/cli.rs:56289` `loop_close_lock_released_by_finish`. |
| Engine closer waits for close lock and goes on | `tests/cli.rs:56328` `loop_engine_closer_waits_for_close_lock`. |
| Archive close lock | `src/loop/close.rs:1616` `archive_close_locked`; existing archive snapshot and cli tests pass with `close.guard` and lock record. |
| Cross-mode refusal: cruise ID with work run, work ID with cruise run, no ID added | `tests/cli.rs:56768` `loop_engine_cross_mode_refusals`. |
| `session start` refused while engine holds issue | `tests/cli.rs:56199`. |
| `navigate cruise stop`, named and all, sessions ended | `tests/cli.rs:55549`; `tests/cli.rs:56692`; `tests/cli.rs:56224`. |
| README Supervisor and Navigator sections, role texts, usage | `loop/README.md`, `loop/roles/supervisor.md`, `loop/roles/navigator.md`, `loop/SKILL.md`, `src/loop/text.rs`; `cargo test --test loop_prompts` 23 passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --check`: pass.
- `cargo clippy --all-targets -- -D warnings`: pass.
- `cargo test`: lib 14 passed; blt-loop unit 62 passed; cli 678 passed, 1 ignored; loop_prompts 23 passed.
- `cd /config/workspace/Billet-b190 && blt-loop fingerprint`: no warnings; result below.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b190
Branch: b190-one-loop-engine-with-two-modes-work-and-cruise
Fingerprint: HEAD bc18b82c1b5b836a4b15601dc0a8285269b00c67 diff 77c3dac653eb untracked e69de29bb2d1
