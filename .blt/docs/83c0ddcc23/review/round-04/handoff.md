# Handoff: B143, round 04

## Summary

The old names do no work. Their `Next:` line runs the right copy with the
same registry and arguments.

## Changes

- D1: Keep `BLT_DIR` unset, empty, or set as it was for the old command.
- D2: Print the absolute path of the copy that refused.
- D3: Keep `Next:` on one line even when a path or argument has a line
  break. Keep line breaks in script paths and link targets.
- D4: Run the printed command in the test to check the path and argument.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: Unset or empty `BLT_DIR` | `tests/cli.rs:11836-11867` checks that both registries are unchanged after the refusal. With the other registry exported, replay claims only the current issue for each case. |
| Round 01 D1: Literal `~` | `tests/cli.rs:11804-11832` checks that replay claims only the issue at the literal path, not the path under `HOME`. |
| D2: Same script | `tests/cli.rs:11896-11950` tests the direct path and a one-command `PATH` change. Neither old call changes the issue. With a stale copy first on `PATH`, both replays start the designer from the right copy. |
| D3: One line | `tests/cli.rs:11871-11892` checks that a registry path with a line break and apostrophe does not split `Next:`. Running only that line claims the issue. `tests/cli.rs:11771-11800` also replays a path with a line break at the end of both the directory name and the link target. |
| D4: Path and argument | `tests/cli.rs:11771-11800` checks that the old command leaves the notes unchanged and that replay writes `rock'n'roll` from the quoted script path. The refusal tests also pass in a copy of the checkout named `O'Brien`. |
| New commands | `tests/cli.rs:8080-8088,8130-8136,31315-31330` checks the three role starts and their stored names. |
| Session roles | `tests/cli.rs:13687-13699` checks both `start` roles. `tests/cli.rs:12799-12817` checks both `one` roles, their stored names and the `arch` prompt. |
| Old names refuse without work | `tests/cli.rs:11676-11740` checks all old names, including both session forms. Each prints the new call; no claim, role document, navigator notes or agent call is made. |
| Old stored roles and notes | `tests/cli.rs:8947-8969` checks that old role notes still guide the next step and that the claim keeps its role name. The session tests check stored names. |
| Help and guides | `tests/cli.rs:17919-18047` checks help and role rules. `git grep` in `loop`, `README.md`, `CONTRIBUTING.md` and `site` found only the old navigator marker and index text, not old commands. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`, `git diff --check` against the base, and
  `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --offline --all-targets --quiet -- -D warnings`
  passed.
- `cargo test --locked --offline --quiet --test cli loop_renamed_command`
  passed all 6 tests. The same command with `-- --test-threads=1` passed
  all 6 in a copy named `O'Brien`.
- `cargo test --locked --offline --quiet` and
  `cargo +1.89 test --locked --offline --quiet` each passed all 382 tests.
- `git status --short` showed only the ten B143 files and no new files.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b143
Branch: b143-name-the-designer-architect-and-navigator-commands-design-arch-and-nav
Fingerprint: HEAD 32f1b01ffd647eba173b048abe2ec6fed4e3632d diff 88c8e2ce1909 untracked e69de29bb2d1
