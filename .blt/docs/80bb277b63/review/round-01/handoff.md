# Handoff: B297, round 01

## Summary

`blt-loop navigate cruise` with no run now says `no cruise runs in this project.` It gives `Next: blt-loop navigate inbox --wait` when a channel is set. An ended run with an unread result still prints that result first.

## Changes

- `src/loop/cruise.rs`: add `no_run_refusal`; `attempt` calls it when no run exists and no ID is given, in place of the usage refusal.
- `tests/cli.rs`: add `loop_cruise_no_run_says_no_cruise_with_and_without_channel`; update `loop_engine_cruise_add_options_and_ended_read` for the new no-run text.
- `loop/README.md`: document the no-run text and the channel `Next:` line.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| No run, no channel | `tests/cli.rs:87908` `loop_cruise_no_run_says_no_cruise_with_and_without_channel` runs `navigate cruise --wait` in a project with no run and no channel; stderr is `blt-loop: no cruise runs in this project.\n`, exit 2, stdout empty, no `usage:` text |
| No run, channel set | same test (`tests/cli.rs:87916`): after `navigate channel DIR`, stderr is `blt-loop: no cruise runs in this project.\nNext: blt-loop navigate inbox --wait\n`, exit 2, no `usage:` text |
| Ended run result first | `tests/cli.rs:70915` (`loop_engine_cruise_add_options_and_ended_read`) prints `Run ended: ...` and `Next: none` for the unread end, then the next call at `tests/cli.rs:70927` gives the new no-run text with no usage |
| Test fails before fix | Before the code change, `cargo test --locked loop_cruise_no_run_says_no_cruise_with_and_without_channel -- --nocapture` failed: `loop ["navigate", "cruise", "--wait"]: "blt-loop: usage: ..." lacks "no cruise runs in this project."`; in a temp project the command printed only the usage line with exit 2 |
| README and help agree | `loop/README.md:880` says `no cruise runs in this project.` and `Next:` is `blt-loop navigate inbox --wait` when a channel is set. Help (`src/loop/text.rs`, `src/loop/help.rs`) lists only usage; the usage line is unchanged and `navigate inbox [--wait]` is already in the top-level help |
| Basic English | New message and README text are short and use one meaning per sentence |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`: ok
- `cargo clippy --locked --all-targets -- -D warnings`: ok
- `cargo test --locked --quiet`: ok (1073 passed, 1 ignored; loop_prompts 23 passed)
- `cargo +1.89 test --locked --quiet`: ok (1073 passed, 1 ignored; loop_prompts 23 passed)

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b297
Branch: b297-say-that-no-cruise-runs-when-a-wait-has-nothing-to-wait-for
Fingerprint: HEAD 6aafbf27a73715441c87ca6091346eaa05f4946f diff 0f03c8d56da0 untracked e69de29bb2d1
Change: 75dcbe19eed53d50a8feeabe5a18c4c708503365
Change base: 6aafbf27a73715441c87ca6091346eaa05f4946f
Change tree: 50f30c4361b771ee1140987e79598a67d0ebdf92
