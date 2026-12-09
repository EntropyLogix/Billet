# Handoff: B143, round 05

## Summary

The printed command starts the full designer role even when a path has a
line break. The session tests check the command sent to the agent.

## Changes

- D1: Keep line breaks in registry paths and template values. Print a
  one-line role command that uses the same script and registry.
- D2: Check the agent prompt for `session one ID design` and
  `session start ID arch`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: Paths and role output | `tests/cli.rs:11808-11866,11938-11955` runs the printed commands for a skill directory with a line break, a script name that ends with a line break, and a registry path with line breaks. The old call leaves the registry as it was. The replay has no error, prints the designer rules and writes the full template. The printed `status` command shows the claimed issue. |
| D2: Session prompts | `tests/cli.rs:12863-12885,13764-13769` checks the prompts and the stored role names. In a copy, setting both prompts to `audit ID` left the stored roles the same and failed both new assertions. The other five session tests passed. |
| New names | `tests/cli.rs:8080-8142,11357-11442,12863-12885,13755-13769,31387-31420` checks direct starts, both session forms, and `nav` subcommands. |
| Old names and exact replays | `tests/cli.rs:11676-11740,11774-11999` checks the new names in `Next:`, no work on refusal, the same script, and literal registry paths and arguments. |
| Old stored roles | `tests/cli.rs:8947-8969` checks old role notes and the stored claim. The session tests above keep `designer` and `architect` as stored names. |
| Help and guides | `loop_shows_people_only_the_usage_forms` passed. `git grep` in `loop`, `README.md`, `CONTRIBUTING.md` and `site` found the old navigator marker and index text, but no old commands. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`, `git diff --check` against the base, and
  `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --offline --all-targets --quiet -- -D warnings`
  passed.
- `cargo test --locked --offline --quiet --test cli loop_renamed_command`
  and `cargo test --locked --offline --quiet --test cli loop_session_`
  passed 7 tests each.
- `cargo test --locked --offline --quiet` and
  `cargo +1.89 test --locked --offline --quiet` passed 383 tests each.
- Git status had the same ten B143 paths and no new files after the probe.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b143
Branch: b143-name-the-designer-architect-and-navigator-commands-design-arch-and-nav
Fingerprint: HEAD 32f1b01ffd647eba173b048abe2ec6fed4e3632d diff 8f3ff88090ea untracked e69de29bb2d1
