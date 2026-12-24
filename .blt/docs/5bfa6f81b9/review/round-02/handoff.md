# Handoff: B293, round 02

## Summary

D1-D4 of round 01 done. Full gates pass: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` (all green).

## Changes

- D1: `src/check.rs` new `usable_issue_numbers` (same scan as `blt list`), exported in `src/lib.rs`; `project_issue_ids` in `src/loop/navigate/save.rs` uses it. A bad file no longer empties the IDs.
- D2: `src/loop/navigate.rs` `print_channel_start`: a running wait is shown for both `listen` settings. `listen start` prints `Listen: start; a wait runs now, do not ask the person for another`. Role text and the two prompt snapshots (`place`, `start`) updated.
- D3: `loop/README.md`: listen paragraph, save paragraph (IDs of this project, on one line, local times), load paragraph (`--talk` prints no `Recent exchanges`).
- D4: listen paragraph in `loop/roles/navigator.md` wrapped to at most 78 characters.

## Evidence

| Item | Evidence |
| --- | --- |
| D1 | Test `loop_navigator_save_keeps_issue_ids_when_one_registry_file_is_bad` asserts `- B1, B2\n` with `.blt/open/broken.md` bad. Case group: bad file in open or closed (same scan for both). With the old `load_all` code the test failed (`cargo test --test cli loop_navigator_save_keeps_issue_ids`: panicked at the assert). |
| D2 | Test `loop_navigator_start_with_listen_start_says_a_wait_runs` asserts the new line with a running `inbox --wait`, and no line while idle. With `listening` limited to `listen always` it failed (panicked at the assert). `loop_navigator_start_shows_talk_and_a_running_wait` (listen always) still passes. |
| D3 | `loop/README.md` text; no test. Basic English kept. |
| D4 | `awk 'length>78' loop/roles/navigator.md` shows no line of the listen paragraph; `loop_prompts` 23 passed. |

## Contract notes

none

## Checks run

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (cli 1054 passed, loop_prompts 23 passed).

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b293
Branch: b293-make-the-navigator-start-and-load-shorter-and-more-exact
Fingerprint: HEAD b1f64208f915c4c003c951044454fb3959af68d4 diff ce146ae6f871 untracked e69de29bb2d1
Change: bd2e10a80e20946bed9e314f628ba77e2d591164
Change base: b1f64208f915c4c003c951044454fb3959af68d4
Change tree: 8c7923f2d3c4d2cd4ce702fac98991da4430a16a
