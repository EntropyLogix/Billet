# Handoff: B299, round 01

## Summary

`navigate say TEXT` wakes nobody. `--wake NAME[,NAME...]|all` wakes the named navigators. `--allow` and `--person` are removed.

## Changes

- `src/loop/navigate/channel.rs`: message field `wake` (list of writer IDs or `all`; a message without it, an old one, wakes all). `wake` flag in the read snapshot. `has_wake` and `wait_unread` use it. `resolve_wake` (names with commas work; unknown or unclear is refused with the list of names). Name `all` is shown as `all (MACHINE)`. A person message is shown as `person, PROJECT`; `person-through` is still read.
- `src/loop/navigate.rs`: new `say`: `--wake` before or after the text, no `talk` refusal, output `Message N sent as SIGNATURE`, `Woken now:`, `Reads later:`.
- `src/loop/cruise.rs`: `cruise --wait` uses `has_wake`.
- Text: `src/loop/help.rs`, `src/loop/text.rs`, `loop/README.md`, `loop/roles/navigator.md`, snapshots.
- Tests: `tests/cli.rs`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1 one common channel | `loop_navigator_channel_say_wakes_only_the_named_navigators`: every navigator reads `plain one`, `plain two` |
| 2 `say` wakes nobody | same test: `Woken now: none`; waiting `inbox --wait` does not return (`try_wait` is none after 600 ms) |
| 2 cruise | `loop_cruise_wait_does_not_return_for_a_message_that_does_not_name_it`: `cruise --wait` returns `Reason: wake` without `quiet ping`; after a named message it returns `Reason: message` with both, in order |
| 3 `--wake`, before or after text, unknown refused, comma name, `all` | same channel test (`--wake wk-b named`, `named --wake`, `wk-c,d`, bad names refused with `Names:` and no message sent, project `all`); unit test `wake_names_may_hold_commas_and_unclear_lists_are_not_one_answer`, `a_project_named_all_is_shown_with_its_machine` |
| 4 all unread at once | channel test: the woken wait prints `plain one`, `plain two`, `named` |
| 5 options removed | `loop_shows_people_only_the_usage_forms`; `grep` for `say --allow`, `say --person` finds nothing in src, loop, tests, README; old `person-through` still parsed (unit test in `channel.rs` temp_store test) |
| 6 signature and output | `loop_navigator_channel_signatures_and_order`: `sent as person, alpha`, `sent as alpha`, `Reads later: beta (seen`, inbox shows `person, alpha (` |
| 7 role text | `loop/roles/navigator.md`, `loop_navigator_role_text_and_docs` |
| Done: text agrees | README, help, role text and snapshots changed together; `loop_prompts` passes |

## Contract notes

none

## Checks run

- `cargo fmt --check`: ok. `cargo clippy --locked --all-targets -D warnings`: ok.
- `cargo test --locked`: unit tests, cli (1072 pass in one run) and `loop_prompts` (23 pass) pass. In one run `loop_engine_stops_when_program_gives_no_version` failed with `Text file busy` (OS error 26); alone it passes twice. It does not touch the channel.

## Disputed

none. Not verified: that the new tests fail without the change. I did not build the old code. The old `say` has no `--wake` and the old waits return for every message, so the new tests would fail on it.

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b299
Branch: b299-let-a-channel-message-wake-only-the-navigators-it-names
Fingerprint: HEAD a99d0fe869f02551832de00916aaf73adfeb9418 diff ea24470ced57 untracked e69de29bb2d1
Change: 9296e83aba00e4a4d61185795eb63dfe1b476a40
Change base: a99d0fe869f02551832de00916aaf73adfeb9418
Change tree: c82c8e4112e7b9207d2bf378c35bac0e82f76cb3
