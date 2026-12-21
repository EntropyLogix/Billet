# Handoff: B250, round 01

## Summary

Added a short bullet in the `## Issues` section of `loop/roles/navigator.md` telling the navigator that `{{LOOP}} session one ID ROLE [--profile NAME] [--role ROLE=NAME[,NAME...]]...` runs one role of an issue and stops, and when to use it instead of cruise. Updated the navigator text test and the two navigate snapshots that embed `loop/roles/navigator.md`.

## Changes

- `loop/roles/navigator.md:222-225`: added one bullet in `## Issues` after the cruise bullets:
  `` `{{LOOP}} session one ID ROLE [--profile NAME] [--role ROLE=NAME[,NAME...]]...` runs one role of an issue and stops. Use it instead of cruise when you want a stop between roles, for example dev now and lead later. ``
- `tests/cli.rs:54586-54598`: asserted that the `## Issues` section of `loop/roles/navigator.md` contains the new lines in `loop_navigator_role_text_and_docs`.
- `tests/snapshots/loop/navigate/place/expected.json`: updated 1 embedded copy of `loop/roles/navigator.md`.
- `tests/snapshots/loop/navigate/start/expected.json`: updated 5 embedded copies of `loop/roles/navigator.md`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `## Issues` names `{{LOOP}} session one ID ROLE [--profile NAME] [--role ROLE=NAME[,NAME...]]...`, says it runs one role and stops, and says when to use it instead of cruise (short Basic English) | `loop/roles/navigator.md:222-225` (2 short sentences wrapped to 4 lines); `git diff loop/roles/navigator.md` |
| Navigator text test covers the new lines | `tests/cli.rs:54586-54598` (`loop_navigator_role_text_and_docs` checks `issues.contains(...)` inside `## Issues`) |
| Full test suite passes | `cargo test --locked --quiet` exited 0 (14 + 80 + 888 + 23 passed, 0 failed, 1 ignored) |
| Navigate snapshots match updated role text | `tests/snapshots/loop/navigate/place/expected.json` (1 replacement) and `tests/snapshots/loop/navigate/start/expected.json` (5 replacements), verified by `cargo test --locked --quiet` (23/23 passed in `loop_prompts`) |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked --quiet`: exit 0
  - `cargo fmt --all -- --check`: passed
  - `cargo clippy --locked --all-targets -- -D warnings`: passed (0 warnings)
  - `cargo test --locked --quiet`: 14 passed, 80 passed, 888 passed (1 ignored), 23 passed; 0 failed
- `cd /config/workspace/Billet-b250 && blt-loop fingerprint`: exit 0, no untracked warnings

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b250
Branch: b250-tell-the-navigator-how-to-run-one-role-and-stop
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff cfdda5762272 untracked e69de29bb2d1
