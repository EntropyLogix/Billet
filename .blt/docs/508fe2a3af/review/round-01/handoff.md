# Handoff: B225, round 01

## Summary

Added the general context rule to the navigator role and changed `navigate find` so closed notes show one short line around the first match. `find TEXT --full` keeps the old full output. Usage, `loop/README.md` and the navigator role text agree.

## Changes

- `loop/roles/navigator.md`: added the exact rule in `In the talk`, removed the old short-answer and long-work bullet, and documented `find TEXT [--full]`.
- `src/loop/navigate/views.rs`: closed notes print one line with place, number, state, and about 160 characters around the first match, cut at UTF-8 character borders. A last line gives the `--full` command.
- `src/loop/navigate.rs`: `find TEXT --full` parsing.
- `src/loop/help.rs`, `src/loop/text.rs`, `loop/README.md`: usage and documentation for `find TEXT [--full]`.
- `tests/cli.rs` and `tests/snapshots/`: cases for long closed notes and updated text snapshots. Updated old exact `find` checks for the new last line.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Rule in `In the talk`, repeated text removed | `loop/roles/navigator.md:37` has the exact rule; the old `Keep answers short. Run no loops or long work unless asked.` is gone. `tests/cli.rs:51861` asserts both. |
| Open notes as before | `tests/cli.rs:56841-56851` checks the long open decision in full, in the old form. |
| Long closed note one line with match | `tests/cli.rs:56852-56867` checks four long closed decisions: one line each, contains match, less than 260 chars, middle match keeps context. |
| Match at start, end, non-ASCII | `tests/cli.rs:56868-56880` checks `START needle`, `needle END`, and valid UTF-8 around `needle` in `żółć`/`日本` text. Cut code uses char bounds at `src/loop/navigate/views.rs:16`. |
| Closed thread one short line | `tests/cli.rs:56881-56886` checks one line with match. |
| Last line tells full text | `tests/cli.rs:56887-56891` checks `Next: blt-loop navigate find needle --full`. `src/loop/navigate/views.rs:758` prints it when closed notes match. |
| `find TEXT --full` prints closed notes in full | `tests/cli.rs:56893-56920` checks full closed decisions, closed thread with result, and open decision, with no `Next:` line. |
| Usage, README, navigator text agree | `src/loop/help.rs:35,215`, `src/loop/text.rs:97`, `loop/README.md:930,954-957`, `loop/roles/navigator.md:97-100`. `tests/cli.rs:51846` passes; snapshots pass. |
| README gates | See Checks run. |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --all -- --check`: ok
- `cargo clippy --locked --all-targets -- -D warnings`: ok
- `cargo test --locked`: 809 passed, 1 ignored; `loop_prompts` 23 passed; doc tests 0 passed.
- `git diff --check`: ok

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b225
Branch: b225-keep-the-navigator-context-small-one-rule-and-short-find-results
Fingerprint: HEAD 27e9a94b628f57b11a445e99db36db70f6bbfdf6 diff 262aa9dd1c94 untracked e69de29bb2d1
Change: 129b653f02d4d41218513840390a1d65dac90b56
Change base: 27e9a94b628f57b11a445e99db36db70f6bbfdf6
Change tree: bca975338e9ce76e1c56d08931ecfeb0b0f59280
