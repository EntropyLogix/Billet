# Handoff: B250, round 02

## Summary

Fixed D1 (`lead-1`). Wrapped the new `## Issues` bullet in `loop/roles/navigator.md` into two source lines with the same wording. Updated `loop_navigator_role_text_and_docs` in `tests/cli.rs` to check that the bullet is in `## Issues`, takes at most two source lines, and matches the full text. Updated the two navigate snapshots that embed `loop/roles/navigator.md`.

## Changes

- `loop/roles/navigator.md:222-223`: changed the four-line bullet to two source lines:
  - Line 222: `` - `{{LOOP}} session one ID ROLE [--profile NAME] [--role ROLE=NAME[,NAME...]]...` runs one role of an issue and stops. ``
  - Line 223: `  Use it instead of cruise when you want a stop between roles, for example dev now and lead later.`
- `tests/cli.rs:54586-54605`: in `loop_navigator_role_text_and_docs`, isolated the `## Issues` section and the `session one` bullet (also stripping a leading `- ` if it is the first bullet and stopping at `\n## ` or `\n\n`), asserted `bullet.lines().count() <= 2`, and asserted exact normalized text equality.
- `tests/snapshots/loop/navigate/place/expected.json`: updated 1 embedded copy of the bullet to two lines.
- `tests/snapshots/loop/navigate/start/expected.json`: updated 5 embedded copies of the bullet to two lines.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (`lead-1`): bullet takes at most two source lines in `## Issues` (case group: source line count and wrapping of the `session one` bullet in `loop/roles/navigator.md`, plus its copies in `place` and `start` snapshots) | `nl -ba loop/roles/navigator.md \| sed -n '222,223p'` shows 2 lines; `git diff --stat` shows `loop/roles/navigator.md \| 2 ++`; `tests/cli.rs:54586-54605` (`loop_navigator_role_text_and_docs`) checks the section, line count `<= 2`, and exact text |
| D1 test fails without the fix | Ran `cd /config/workspace/Billet-b250 && cargo test --locked --test cli loop_navigator_role_text_and_docs -- --exact` before editing `loop/roles/navigator.md`: exit 101, panicked at `tests/cli.rs:54601:5` printing the four-line bullet |
| D1 keeps full command, what it does, and when to use it instead of cruise in Basic English | `loop/roles/navigator.md:222-223`; `tests/cli.rs:54602-54605` exact `assert_eq!` passes |
| Navigate snapshots match the two-line role text | `tests/snapshots/loop/navigate/place/expected.json` (1 replacement, `1 +-`) and `tests/snapshots/loop/navigate/start/expected.json` (5 replacements, `5 +-`); `cargo test --locked --quiet` passed 23/23 snapshot tests |
| No change to how the command runs | `git diff --stat` shows only 4 files: `loop/roles/navigator.md`, `tests/cli.rs`, `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/loop/navigate/start/expected.json` |
| Full test suite passes | `cargo test --locked --quiet` exited 0 (14 + 80 + 888 + 23 passed, 0 failed, 1 ignored) |

## Contract notes

None.

## Checks run

- `cd /config/workspace/Billet-b250 && cargo test --locked --test cli loop_navigator_role_text_and_docs -- --exact` (before fixing `loop/roles/navigator.md`): exit 101, failed at `tests/cli.rs:54601:5` (`0 passed; 1 failed`)
- `cd /config/workspace/Billet-b250 && cargo fmt --all -- --check && cargo clippy --locked --all-targets --quiet -- -D warnings && cargo test --locked --quiet && git diff --check`: exit 0
  - `cargo fmt --all -- --check`: passed
  - `cargo clippy --locked --all-targets --quiet -- -D warnings`: passed
  - `cargo test --locked --quiet`: 14 passed, 80 passed, 888 passed (1 ignored), 23 passed; 0 failed
  - `git diff --check`: passed
- `cd /config/workspace/Billet-b250 && git status --short`: only the 4 expected modified files, no untracked files
- `cd /config/workspace/Billet-b250 && blt-loop fingerprint`: exit 0, no untracked warnings

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b250
Branch: b250-tell-the-navigator-how-to-run-one-role-and-stop
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 7abdef635c0d untracked e69de29bb2d1
Change: 912f55942f9387bbf78acc2099035b329a5a77e9
Change base: da586d9b846cfa53ed25834b064d792d78bd98fd
Change tree: 37e434982e0c3de053c5adb11dad7a729606f234
