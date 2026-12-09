# Handoff: B143, round 01

## Summary

Use `design`, `arch` and `nav` as command names. Keep the stored role names.
The person asked to go ahead without a design review first.

## Changes

- Use `design` and `arch` as ROLE in `session start` and `session one`.
- Refuse the old names before any role runs. Give the new form in `Next:`.
- Update help, next steps, skill rules, guides and the site.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `design`, `arch` and `nav` run their roles | `tests/cli.rs:7796` checks the designer and architect headings and claims. `tests/cli.rs:31107` checks the navigator heading, notes and subcommands. |
| `session start` and `session one` take `design` and `arch` | `tests/cli.rs:11350` checks the design prompt and session name. `tests/cli.rs:13370` checks both start forms and stored session names. `tests/cli.rs:12552` checks both one-role forms, their session names and the arch prompt. |
| The old names run nothing and give the new command | `tests/cli.rs:11669` checks exit 2, empty stdout and the exact `Next:` line for all three commands and both session forms. It checks quoted arguments and the fallback path, and that the issue, notes, role files and agent calls did not change. |
| Stored data still works | `tests/cli.rs:8891` checks old `designer first:`, `architect first:`, `design ready:` and `contract ready:` notes. `tests/cli.rs:11350` checks the old profile keys and session name, and `tests/cli.rs:31107` checks old-format navigator notes. |
| No old name is shown as a command | `tests/cli.rs:17711` checks help and role rules. A `git grep` for the old command names in `loop`, `README.md`, `CONTRIBUTING.md` and `site` found only the navigator file marker and index signature. Those name the role, not the command. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`, `git diff --check` and `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` passed. After the final change to argument quoting in the refusal path, `cargo test --locked --quiet --test cli loop_renamed_commands_refuse_without_work` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b143
Branch: b143-name-the-designer-architect-and-navigator-commands-design-arch-and-nav
Fingerprint: HEAD 922ffa18fe481cf33d1fa94c7c9b654bf4c1576e diff b325796ddf4d untracked e69de29bb2d1
