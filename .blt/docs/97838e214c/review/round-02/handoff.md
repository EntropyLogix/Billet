# Handoff: B247, round 02

## Summary

Fixed all five round-01 decision items (`D1`-`D5`), added the missing tests for active cruise wake, live concurrent `inbox` + `inbox --wait` race termination, and secondary-first pair journal recovery, proved each fault fix and mutants `M11c` and `M13` fail without the fix/test in an isolated copy under `tmp/verify-r02` (removed after), and passed all README gates.

## Changes

- `D1` (`src/loop/cruise.rs`): extracted `emit_cruise_with_shared` from `wait_cruise` and used it in `ended_run_read` (both `end.taken` and `!end.taken` branches) and both call sites in `attempt`. Ended cruise runs now read, print (including `SharedDir::Unavailable` and `ChannelError` error blocks before `Next: none`), and advance the channel cursor only after complete output via `channel::with_unread`.
- `D2` (`src/loop/navigate/views.rs`, `src/loop/navigate.rs`): in `Nav::find`, prepend `-- ` when `!self.shared && text.starts_with(b"shared:")`. In `prefix_find_arg`, remove the early-skip checks so shortened shared searches always prepend one outer `shared:` prefix for both unquoted and quoted arguments.
- `D3` (`src/loop/navigate/edits.rs`): added `existing_decisions` and `move_decision_chains`; updated `check_decision_chains` to refuse `cannot move with cross-notebook decision chain` only when a live replacement edge or shared chain root links a moved decision with an existing unmoved decision (including through a removed root). Updated both `move_cross_topic` and `move_cross_chapter` to drop stale `replaced_by` targets with `.and_then(|number| decision_map.get(&number).copied())`, preserve chain membership among moved decisions that shared a removed root by re-rooting to the smallest moved new number in destination, and remove stale/moved entries from source `meta.chain` without dropping unmoved chains sharing a removed root.
- `D4` (`src/loop/navigate.rs`): added `Nav::quiet`, `Nav::repair_next`, and `Nav::deny_msg`; set `self.shared = true` in `Nav::shared` before `setup`; routed `not_made`, `layout` non-dir refusal, `need_dir` `State::Missing`/`State::Empty`, and `setup` `mkdir_p` failure through `repair_next` (`Next: <loop> navigate shared DIR` for shared notes); suppressed stderr in `print_shared_start` via `self.quiet = true` (restored with `saved`); emitted `shared notes are not set up.` for `State::Empty` and `shared notes are not readable.` for `State::Missing` in `print_shared_start` with `Next: <loop> navigate shared DIR`.
- `D5` (`tests/cli.rs`): expanded `loop_navigator_cruise_reads_shared_channel_and_wakes` (active wait wake on live `say` with `CRUISE_GATE=dev` and `BLT_LOOP_WAIT=30`, plus ended-run unread message, malformed channel, and unavailable shared dir cases), `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` (real concurrent `inbox` process racing with `inbox --wait` while `wait` retries and finishes on a later foreign message), `loop_navigator_pair_journal_recovery_rolls_back_and_commits_forward` (asserts `primary == proj_dir`, `secondary == shared_real`, and non-vacuous `done` bytes; adds secondary-first rollback and forward commit via `find shared:anything`), `loop_navigator_shared_setup_refusal_config_and_compatibility` (`D4` cases), `loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes` (`D2` cases), and `loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover` (`D3` cases).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 case group: ended cruise run channel read/output/advance (unread message, `ChannelError::Malformed`, `SharedDir::Unavailable` before `Next: none`) | `tests/cli.rs:76372` (`loop_navigator_cruise_reads_shared_channel_and_wakes`): waits for `end` after `answer B1 stop`, calls `say after-end-msg`, verifies `--- shared messages ---` before `Next: none` and empty `inbox`; verifies malformed and unavailable errors before `Next: none` — passed |
| D1 failure without fix | Isolated copy `tmp/verify-r02` (removed after): reverted `ended_run_read` to skip `emit_cruise_with_shared`; `cargo test --locked --test cli loop_navigator_cruise_reads_shared_channel_and_wakes -- --exact --nocapture` failed (`exit=101`, `panicked at tests/cli.rs:76436:10: ended cruise must print shared messages`) |
| D2 case group: `find --full` `Next:` routing when text starts with `shared:` (project unquoted/quoted and shared unquoted/quoted) | `tests/cli.rs:75520` (`loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes`): closed project decisions `shared:literal` and `shared:two words`, closed shared decisions `shared:ops.other` and `shared:two words`; checks emitted `Next:` lines and runs each full command — passed |
| D2 failure without fix | Isolated copy `tmp/verify-r02`: reverted `views.rs` `-- ` check and `navigate.rs` `prefix_find_arg`; `cargo test --locked --test cli loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes -- --exact --nocapture` failed (`exit=101`, `panicked at tests/cli.rs:75646:5: Next: blt-loop navigate find shared:literal --full`) |
| D3 case group: cross-notebook topic and chapter moves after `remove decision` (removed predecessor, removed successor, two moved decisions sharing removed root preserving chain, removed root shared with existing unmoved decision refused) | `tests/cli.rs:75712` (`loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover`): `rm1.t1`/`rm1.t2` topic moves, `rm2` chapter move checking source stale drop + destination `chain["13"] == 12` + `reopen decision` refusal, `rm3` chapter move dropping stale `replaced_by`, `rm4.a` refusal when unmoved `20` shares removed root `18` — passed |
| D3 failure without fix | Isolated copy `tmp/verify-r02`: reverted `existing` checks in `check_decision_chains`; `cargo test --locked --test cli loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover -- --exact --nocapture` failed (`exit=101`, `panicked at tests/cli.rs:51964:9: ["move", "shared:rm1.t1", "general"]: blt-loop: cannot move with cross-notebook decision chain`) |
| D4 case group: shared setup and layout refusals never emit `place DIR` or `navigate make`, never leak stderr on `navigate`/`navigate load`, and refuse empty/corrupt shared dirs with `Next: blt-loop navigate shared DIR` | `tests/cli.rs:75170` (`loop_navigator_shared_setup_refusal_config_and_compatibility`): foreign file in `shared DIR`, regular file at `shared DIR`, corrupt `index.md` (`navigate`, `navigate load`, `topic shared:x`), empty shared dir (`navigate`, `navigate load`, `topic shared:x`) — passed |
| D4 failure without fix | Isolated copy `tmp/verify-r02`: reverted `repair_next`, `deny_msg`, and `State::Empty` check in `print_shared_start`; `cargo test --locked --test cli loop_navigator_shared_setup_refusal_config_and_compatibility -- --exact --nocapture` failed (`exit=101`, `panicked at tests/cli.rs:75390:5: Next: blt-loop navigate place DIR`) |
| D5 (1) active cruise wait wake on live `say` (kills `M11c`) | `tests/cli.rs:76372` (`loop_navigator_cruise_reads_shared_channel_and_wakes`): spawns `cruise` with `CRUISE_GATE=dev` and `BLT_LOOP_WAIT=30`, sends `live-cruise-wake`, asserts elapsed `< 10s`, output contains message, not `Run ended:`, and `inbox` is empty — passed; `M11c` (`let has_msg = false;`) in `tmp/verify-r02` failed (`exit=101`, `panicked at tests/cli.rs:76468:5: cruise wait did not wake promptly on foreign message: 29.702670307s`) |
| D5 (2) live concurrent `inbox` reader + `inbox --wait` race termination | `tests/cli.rs:76004` (`loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`): spawns live `inbox --wait` and live `inbox` reader racing on `live-reader-msg` (retries up to 5 times, asserts `reader` won at least once), verifies `waiter` keeps polling, sends `after-live-reader`, asserts `waiter` exits 0 with only `after-live-reader` — passed (existing simulated cursor-race check also kept for `M11a`) |
| D5 (3) secondary-first pair journal recovery rollback and forward commit (kills `M13`) | `tests/cli.rs:76548` (`loop_navigator_pair_journal_recovery_rolls_back_and_commits_forward`): asserts `primary == proj_dir`, `secondary == shared_real`, `p_done_bytes != p_orig`, `s_done_bytes != s_orig`, and runs both rollback and forward commit with `find shared:anything` — passed; `M13` (`recover_one(path, plan, true)?;` in `!pair.primary && committed`) in `tmp/verify-r02` failed (`exit=101`, `panicked at tests/cli.rs:76719:5: assertion left == right failed`) |
| No comments in added/edited Rust code | `git diff main -- 'src/*.rs' 'src/**/*.rs' 'tests/*.rs' \| rg '^\+.*(//\|/\*)'` -> empty; `rg -n '//\|/\*' src/loop/navigate/channel.rs` -> empty |

## Contract notes

- CA1: done — `print_shared_start` in `src/loop/navigate.rs` keeps project start/load output working, suppresses stderr via `quiet: true`, and emits the named refusal (`shared notes are not readable.` or `shared notes are not set up.`) with `Next: blt-loop navigate shared DIR` in the shared section; covered by `tests/cli.rs:75170` (`loop_navigator_shared_setup_refusal_config_and_compatibility`).
- CA2: done — `navigate()` runs `check_pause` only after routing and only when `!nav.shared` (and `move_cross_*` pauses on the project side); covered by `tests/cli.rs:75520` (`loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes`).

## Checks run

- `cargo fmt --all && cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked -- --quiet`: passed (exit 0; 14 lib, 0 bin `blt`, 80 bin `blt-loop`, 894 `tests/cli.rs` with 1 ignored, 23 `tests/loop_prompts.rs`, 0 `tests/test_paths.rs`, 0 doc-tests).
- `cargo +1.89 test --locked -- --quiet`: passed (exit 0; same counts).
- Fault-fix and mutant checks in `tmp/verify-r02` (deleted after): `D1`, `M11c`, `D2`, `D3`, `D4`, and `M13` all exited `101` on their target assertions.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b247
Branch: b247-share-navigator-notes-and-a-message-channel-between-projects
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 69e6cdd928f0 untracked 1b35184ed01e
