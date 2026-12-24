# Handoff: B300, round 01

## Summary

`navigate say` refuses unknown `--` options with the usage and sends nothing; `--` ends the options, so all after it is text. The `Reads later:` line shows `NAME (listens)` for a listening navigator and `NAME (seen TIME)` for the others.

## Changes

- `src/loop/navigate.rs`: `say` parses options only before `--`; it refuses any `--` argument other than `--wake` and a `--wake` value that starts with `--`. It renders a later listener as `NAME (listens)` and others as `NAME (seen TIME)`.
- `src/loop/navigate/channel.rs`: `Sent.later` holds an optional seen time; `None` means the navigator listens now.
- Text and snapshots: `loop/README.md`, `src/loop/help.rs`, `src/loop/text.rs`, `tests/snapshots/usage.json`, `tests/snapshots/loop/navigate/place/expected.json`.
- Tests: `tests/cli.rs` in `loop_navigator_channel_say_wakes_only_the_named_navigators`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1 unknown options refused with usage, nothing sent | `tests/cli.rs:85651-85666`: `--person`, `--allow`, `--wakeup` before and after text, `--person` after `--wake`, and `--wake --person` each give code 2, empty stdout, stderr equal to `blt-loop: <usage>`, and unchanged `writer_a` file bytes |
| 1 `--` ends options | `tests/cli.rs:85668-85680`: `say -- --person TEXT` sends text `--person TEXT`; `say -- --wake all` sends text `--wake all` with `Woken now: none`; inbox lines end with both texts |
| 1 quoted option is text | `tests/cli.rs:85672-85680`: `say "use --person"` sends and inbox line ends with `use --person` |
| 2 listener and seen labels | `tests/cli.rs:85609-85613`: while wk-b listens, `plain_two` has `wk-b (listens)`, `wk-c,d (seen `, exactly 2 `(seen ` rows, and no `seen listens now`; `tests/cli.rs:85683-85685`: after the wait ends, `everyone` has `wk-b (seen ` |
| Fault fix fails without change | Point 2: before the code change, `cargo test --locked --test cli loop_navigator_channel_say_wakes_only_the_named_navigators -- --exact` failed at `tests/cli.rs:85610` with `Reads later: wk-b (seen listens now), ...` instead of `wk-b (listens)`. Point 1: with only point 2 fixed, the same command failed at `tests/cli.rs:85662` with `["say", "--person", "TEXT"]: left: Some(0) right: Some(2)` |
| README and help agree | `loop/README.md:855-865`, `src/loop/help.rs:37,199`, `src/loop/text.rs:105` all show `say [--wake NAME[,NAME...]|all] [--] TEXT`; `loop_prompts` and help tests pass |

## Contract notes

none

## Checks run

- `cargo fmt --check`: ok.
- `cargo clippy --locked --all-targets -- -D warnings`: ok.
- `cargo test --locked`: unit 162 pass; cli 1072 pass, 1 ignored; loop_prompts 23 pass; doc tests 0.

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b300
Branch: b300-refuse-unknown-options-in-a-channel-message
Fingerprint: HEAD 6aafbf27a73715441c87ca6091346eaa05f4946f diff 27d966801b4e untracked e69de29bb2d1
Change: a41e0302fcaae9a09904e4f63b0f45b3888bffd6
Change base: 6aafbf27a73715441c87ca6091346eaa05f4946f
Change tree: 447f83893bae2a978bd1b29785726e7034a2daae
