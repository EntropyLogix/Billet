# Handoff: B216, round 01

## Summary

`blt-loop navigate load` loads the newest saved state, `blt-loop navigate load N` loads state N, and both print the navigator start output, then the saved state. `blt-loop navigate load --list` lists saved states newest first. `blt-loop navigate save` keeps the 10 newest states of the project. `save`, the navigator role text and `loop/README.md` name `blt-loop navigate load`.

## Changes

- `src/loop/navigate.rs`: `load` with no number loads the newest state; `load --list` lists; shared `print_start` prints the start output.
- `src/loop/navigate/save.rs`: keeps 10 newest states and removes older ones after the write; newest-first list with short INSTRUCTION start; `load` prints start output and saved state; no-saved-state and refusal messages; start output once per agent session.
- `loop/README.md`: rules for saved states, `load`, `load N`, `load --list`, and the once-per-session start output.
- `loop/roles/navigator.md`: names `{{LOOP}} navigate load` as one command.
- `src/loop/help.rs`, `src/loop/text.rs`: `load --list` usage.
- `tests/cli.rs`: tests for load newest, `load N`, `load --list`, no saved state, missing number refusal, save keeping 10 states, and the once-per-session rule.
- `tests/snapshots/loop/navigate/start/expected.json`, `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/usage.json`: text and usage updates.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `load` loads newest and `load N` loads state N. | `tests/cli.rs:51988` `loop_navigator_save_and_load_claude_session`: after save 1, `load` and `load 1` print start output and saved state 1; after save 2, `load` prints state 2 and `load 1` prints state 1. |
| Both print the same start output as `navigate`, then the saved state; INSTRUCTION is easy to find. | Same test asserts exact `format!("{start}--- saved state 1 ---\n\n{saved}")` where `start` is `navigate` output and `saved` contains `INSTRUCTION: continue the talk`. `loop_navigator_save_and_load_codex_session` and `loop_navigator_save_and_load_agy_session` assert `Role:  navigator` start and saved state end. |
| Simple rule when the start output is already in the session. | `tests/cli.rs:51988`: after `load` or `navigate` prints the start output for a `CLAUDE_CODE_SESSION_ID`, a later `load` with that ID prints only the saved state; another ID prints the start output. Rule in `loop/README.md`. |
| `load --list` lists newest first, one short line with number, date and INSTRUCTION start; loads nothing. | `tests/cli.rs:51988` checks state 2 before state 1 and both instructions. `tests/cli.rs:52797` checks 10 lines in order `13` to `4` and a long instruction cut with `...`; line shorter than 120 bytes. `load --list` prints no start output. |
| `save` keeps 10 states, removes only older states after writing, removes no other file, does not reuse a number. | `tests/cli.rs:52797` `loop_navigator_save_keeps_ten_newest_states`: after 12 saves, states 1 and 2 are gone and 3 to 12 exist; `keep.txt`, `0.txt`, `notes` remain; a failed save keeps 3 to 12; the next save is 13 with 4 to 13 present and `13.txt` holds the full instruction. |
| No saved state: `load` and `load --list` say so with `Next:`; missing number is refused. | `tests/cli.rs:52569` `loop_navigator_save_refuses_other_agents_and_lists_none`: both print `No saved navigator states.\nNext: blt-loop navigate save\n`; `load 1` refuses with `there is no saved navigator state 1.` and a `Next:` line; `load x` refuses. |
| `save` Next line, role text and README name the one command `blt-loop navigate load`. | `tests/cli.rs:51988` asserts `Next: start a new session with blt-loop navigate load\n`; `tests/cli.rs:51711` checks role phrase `tell the person to start a new session with {{LOOP}} navigate load.` and README phrases `the one command blt-loop navigate load`, `prints the start output once in an agent session`, `removes older ones after it writes the new state`; `cargo test --locked --test loop_prompts` passed 23 tests. |
| Texts agree, in Basic English. | `tests/cli.rs:51711` passes; `loop_prompts` snapshot run passed 23 tests. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked`: `tests/cli.rs` 804 passed, 1 ignored; `tests/loop_prompts.rs` 23 passed; 0 failed. Total 827 passed, 1 ignored.
- `git diff --check`: pass.
- `cargo test --locked --test loop_prompts`: 23 passed after the final snapshot encoding fix.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b216
Branch: b216-print-the-navigator-role-and-open-threads-with-navigate-load
Fingerprint: HEAD 3ed8d637a34c45d3419f3d7741066fb25193c7bb diff 34cdcc6f19a6 untracked e69de29bb2d1
Change: 87c9f885bae99f4c522e622eb3f010430315a4e4
Change base: 3ed8d637a34c45d3419f3d7741066fb25193c7bb
Change tree: fcc96320ec333f61de4693afc40a0e170f01d086
