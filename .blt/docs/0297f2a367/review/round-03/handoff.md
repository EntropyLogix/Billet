# Handoff: B301, round 03

## Summary

D8 (lead-1) is fixed the short way from the navigator's note of round 03: `navigate` no longer writes the `started` file. `started` is only read, as before, for old states. So registration is only `root` and `sessions`, which round 02 already made all or nothing. With an unwritable `started` the session is registered and the start is normal. D1-D7 are not changed in this round.

## Changes

- `src/loop/navigate/transcripts.rs`: `mark_start` removed (it was the only writer of `started`).
- `src/loop/navigate.rs` (`Nav::start`): the call of `mark_start` removed; `mark_notes_seen` stays.
- `src/loop/navigate/talk.rs`: not changed; `registered` still reads `started` for old states.
- `tests/cli.rs`:
  - new `loop_navigator_start_writes_no_started_file`;
  - `loop_navigator_old_registration_without_root_keeps_its_project`: the old state with only `started` is now made by the test (`fs::write(main_dir.join("started"), "claude:s1\n")`), after an assertion that `navigate` wrote no `started`;
  - `loop_navigator_session_stays_the_navigator_of_its_first_project`: the bytes kept for the first project are now `sessions` and `root` (no `started` is written);
  - `loop_navigator_role_session_is_not_registered_and_keeps_nothing`: asserts that no `started` file is there, in place of its old content.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D8: no `started` write; unwritable `started` does not stop registration | `tests/cli.rs:60291` `loop_navigator_start_writes_no_started_file`: after `navigate` as `claude:s1`, `!dir.join("started").exists()` (line 60302); with `started` made a directory, `navigate` as `claude:s2` starts with `Role:  navigator\n` (no failure line), `sessions` keys are `["claude:s1", "claude:s2"]`, `started` is still a directory, and `load` starts with `Loaded now: `. |
| D8: test fails without the fix | Mutant: put back a `started` write in `Nav::start` after `mark_notes_seen`. `cargo test -q --locked --test cli -- loop_navigator_start_writes_no_started_file` gave `panicked at tests/cli.rs:60302:5: assertion failed: !dir.join("started").exists()`, `test result: FAILED. 0 passed; 1 failed`. Source put back after. |
| D8: `root`/`sessions` all or nothing (round 02) | `loop_navigator_registration_changes_nothing_when_a_write_fails` passes, not changed. |
| D7: old state with only `started` is still read | `loop_navigator_old_registration_without_root_keeps_its_project` passes with a `started` file written by the test (no `root`, no `sessions`): `load --list` and `navigate` in the other project start with the foreign-project line. |
| D1-D6 | Not changed in this round. All 153 `loop_navigator_` tests pass (`cargo test -q --locked --test cli -- loop_navigator_`). |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy -q --locked --all-targets -- -D warnings`: exit 0.
- `cargo clippy -q --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test -q --locked --no-fail-fast`: all pass (14, 185, 1080 with 1 ignored, 23). The first full run had 2 failures (`loop_navigator_session_stays_the_navigator_of_its_first_project`, `loop_navigator_role_session_is_not_registered_and_keeps_nothing`): both read the `started` file that is no longer written; their assertions were changed as in `Changes`, then the full run passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b301
Branch: b301-keep-talks-apart-and-show-the-read-line-first-in-navigate-load
Fingerprint: HEAD 99fc27613cc210008cc2e508f456bc9878f9b32a diff 0262189e09de untracked e69de29bb2d1
Change: 7e0f56036b593399b4251f76776978ac8edb1977
Change base: 99fc27613cc210008cc2e508f456bc9878f9b32a
Change tree: 348113f33c748081dd3379d648fea8777a1d8e80
