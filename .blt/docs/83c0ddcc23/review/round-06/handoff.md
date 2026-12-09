# Handoff: B143, round 06

## Summary

D1 is fixed: `render` replaces template marks in one pass, so marks inside
values stay as text. The navigator command is now `navigate` (contract
note 2026-12-09 06:20:58); `nav` is an old name and refuses.

## Changes

- D1: `loop/bin/loop` `render` (line 361) passes the values in the
  environment and replaces each `{{NAME}}` once with awk. It does not scan
  replaced text again.
- Navigator: `navigate` replaces `nav` in `loop/bin/loop` (usage, `Next:`
  lines, dispatch), `loop/SKILL.md`, `loop/README.md`, `loop/roles/*.md`,
  `README.md`, `site/index.html` and `tests/cli.rs`. `nav` and `navigator`
  both refuse with the `navigate` form in `Next:` (same script, registry
  and arguments).
- Kept as stored data: the notes file marker `blt-loop navigator v1`, the
  `navigator` loop-file key, `--by navigator`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: marks in values | `tests/cli.rs:11992` (`loop_renamed_command_next_keeps_template_marks_in_values`): one registry at a path with a line break and `{{MAIN_BRANCH}}`, a second at a path with `none`, the same issue ID. The old call changes neither registry; the replay claims only the first issue (`designer`), prints the full rules and writes the full template; the `status` command from the rules reports it claimed by `designer`; the second stays open and unchanged. Mutant: with `render` scanning replaced text again, this test fails and the other 7 pass. |
| New name `navigate` | `tests/cli.rs` `navigate` subcommands (`make`, `place`, `chapter`, `use`, `topic`, `decide`, `open`, `done`, `show`, `move`); all `Next:` and usage text tests use `navigate`. |
| Old names refuse | `tests/cli.rs:11686-11730`: `navigator` and `nav`, bare and with arguments, refuse with `navigate ...` in `Next:`; `tests/cli.rs:~11800` replays `navigator open ...` to `navigate open ...`. The registry is unchanged. |
| Earlier items | `design`, `arch`, ROLE words and old role notes: tests as in round 05 (`loop_renamed`, `loop_session_`), all pass. |
| No old command in text | `git grep -nE "blt-loop (designer\|architect\|navigator\|nav)\b" -- loop README.md CONTRIBUTING.md site` finds only the notes-file marker text `blt-loop navigator`, which is stored data. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`
  pass.
- `cargo clippy --locked --offline --all-targets --quiet -- -D warnings`
  passes.
- `cargo test --locked --offline --quiet` and
  `cargo +1.89 test --locked --offline --quiet`: 13 + 371 tests pass each.
- `cargo test --test cli loop_renamed`: 8 pass.
- Git status: the same ten B143 paths, no new files.

## Disputed

None.

## Unrelated problems recorded

None (B147 is recorded already).

Worktree: /config/workspace/Billet-b143
Branch: b143-name-the-designer-architect-and-navigator-commands-design-arch-and-nav
Fingerprint: HEAD 32f1b01ffd647eba173b048abe2ec6fed4e3632d diff c7487dadb281 untracked e69de29bb2d1
Change: f627d60ede100748bb503f5e3de2702f6122cb46
Change base: 32f1b01ffd647eba173b048abe2ec6fed4e3632d
Change tree: 96765daec8a1d8daebbfb5291874aebb5074637c
