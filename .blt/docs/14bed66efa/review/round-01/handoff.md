# Handoff: B275, round 01

## Summary

Shared notebook chapters now appear in the navigator start when they are
open. Each line has the chapter name, summary and a command that reads the
shared chapter. Closed chapters and notebooks without custom chapters stay
out of the list.

## Changes

- `src/loop/navigate.rs` lists open shared chapters before the current shared
  index and routes the read command with the `shared:` prefix.
- `tests/cli.rs` covers no chapter, two open chapters, a closed chapter and
  chapter text that must stay out of the start output.
- `loop/roles/navigator.md` and `loop/README.md` document the chapter list.
- Navigator start snapshots were updated in `tests/snapshots/loop/navigate/`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| No custom chapters | `cargo test --test cli loop_navigator_shared_start_lists_open_chapters -- --exact` passed the no-chapter assertion. |
| Two open chapters | The same test passed assertions for `alpha` and `beta`, including summaries and `show chapter shared:...` commands. |
| Closed chapter omitted | The same test passed the assertion that `closed` is absent. |
| Chapter text omitted | The same test passed the assertion that the `hidden` topic text is absent. |
| Snapshot and documentation updates | `cargo test --test loop_prompts loop_prompts -- --exact` passed all 23 snapshot tests. |
| README gates | `cargo fmt`, `cargo clippy --all-targets --all-features -- -D warnings`, and `cargo test --all-targets --all-features` passed. |

## Contract notes

- none

## Checks run

- `cargo fmt`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-targets --all-features` — 973 passed, 1 ignored
- `git diff --check`

## Disputed

- none

## Unrelated problems recorded

- none

Worktree: /config/workspace/Billet-b275
Branch: b275-show-the-chapters-of-the-shared-notebook-at-the-navigator-start
Fingerprint: HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff a48b80b4cb95 untracked e69de29bb2d1
