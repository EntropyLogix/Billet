# Handoff: B143, round 03

## Summary

The old names still refuse without work. `Next:` keeps the same registry
and uses the same copy of the script.

## Changes

- D1: Keep `BLT_DIR` when it is set, even if it is empty.
- D2: Use bare `blt-loop` in the refusal only when it points to the copy
  that ran. Else use the quoted path of that copy.
- Keep the new commands and the stored role names from the earlier rounds.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: Empty `BLT_DIR` | `tests/cli.rs:11822-11833` checks that the refusal leaves both registries as they were. Running `Next:` with another registry exported claims only the issue in the current project. Before the fix it claimed the other issue. |
| D2: Same copy of the script | `tests/cli.rs:11838-11870` puts an old copy on `PATH`. The refusal leaves the registry as it was. Running `Next:` starts the designer from the new copy. Before the fix it ran the old copy and exited 2. |
| Round 01 D1: Literal `~` | `tests/cli.rs:11775-11802` checks that running `Next:` keeps `~` in `BLT_DIR` and does not change the other registry. |
| New commands | `tests/cli.rs:8076-8083`, `8125-8130` and `31239-31251` check the three role starts. |
| Session roles | `tests/cli.rs:13607-13618` checks both `start` roles and their stored names. `tests/cli.rs:12720-12739` checks both `one` roles, stored names and the `arch` prompt. |
| Old names refuse without work | `tests/cli.rs:11671-11743` checks the refusal, exact `Next:` text and no role work for all old names, including both session forms. |
| Stored roles and notes | `tests/cli.rs:8942-8964` checks that old role notes still guide the next step and that the claim keeps its stored name. The session tests check stored session names. |
| Help and guides | `tests/cli.rs:17840-17968` checks help and role rules. `git grep` for the old command names in `loop`, `README.md`, `CONTRIBUTING.md` and `site` found only the stored navigator marker and index text. |

## Contract notes

None.

## Checks run

- `cargo test --locked --quiet --test cli loop_renamed_command`: the two new tests failed as expected before the fix; all four passed after it.
- `sh -n loop/bin/loop`, `git diff --check` against the base and `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` each passed all 380 tests.
- `git status --short` showed only the ten B143 files, with no new files.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b143
Branch: b143-name-the-designer-architect-and-navigator-commands-design-arch-and-nav
Fingerprint: HEAD 922ffa18fe481cf33d1fa94c7c9b654bf4c1576e diff 988c2e6e1c37 untracked e69de29bb2d1
