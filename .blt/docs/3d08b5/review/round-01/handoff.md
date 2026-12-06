# Handoff: B99, round 01

## Summary

`blt update ID ... --if-version V` refuses the write when the issue file is not at V. `blt show` gives V (`Version:` line, JSON `version`). V is the FNV-1a 64 hash of the issue file bytes, 16 hex digits. Workflow text, four roles, `loop/README.md`, the `Write:` line, README, SPEC and help say the rule. The earlier code of this round was kept and checked; tests were added.

## Changes

- `src/store.rs`: `version_of(text)` (FNV-1a 64, 16 hex digits).
- `src/clock.rs`: `history_stamp(iso)` turns `updated_at` into the History form; `None` for a bad value.
- `src/text.rs`: `TextKind::Version`; an empty value is the usage error `--if-version needs the version from blt show` (exit 2, before the lookup).
- `src/commands.rs`: `if_version` in `ARGS_UPDATE` (so help, completion, MCP get it), syntax, option text, example; `cmd_show` gives `Version:` (before `Blocks:`) and JSON `version` (after `updated_at`) from `Loaded.text`; `cmd_update` checks after the `--release` check, under the write lock, on the text of the same `load`.
- `src/instructions.rs`: the workflow line of the design.
- `loop/roles/{designer,architect,dev,lead}.md`, `loop/README.md`, `loop/bin/loop` (`Write:` line).
- `README.md`, `SPEC.md` (Issue Workflow `show` point and `update` point, "Read JSON", Agent Instructions Line).
- `tests/cli.rs`: new tests and changed old tests (see Disputed).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| V is FNV-1a 64 of the file, 16 hex, known vectors | `tests/cli.rs` `version_is_fnv1a_64_of_the_issue_file`: vectors `""`, `a`, `foobar`; `show` V equals `version_of` of the file read from disk |
| `Version:` before `Blocks:`/`Ready:`, JSON `version` after `updated_at`, open and closed | `show_gives_the_version_for_every_status` |
| Any file change gives a new V; `show` twice gives the same V | `every_change_of_the_file_changes_the_version` (note, `-p`, claim, dep, defer, unclaim, hand edit of one byte) |
| Current V writes, prints `updated ID`, exit 0; all fields; no-op; closed `--release` | `update_with_the_current_version_writes` |
| Refusal: exact stderr, exit 1, tree byte for byte the same, handle for number and key, value as given | `update_with_an_old_version_is_refused` |
| `updated_at: null` form | `refusal_without_a_time_of_change` |
| Without `--if-version` no check | `update_without_if_version_has_no_check` |
| Empty value (exit 2, usage text); `--if-version` alone gives today's error; unknown ID first; `--release` on open issue before the check; version check before `-p 9`; wrong V with a used `--number` gives the version refusal; right V with used number gives `number ... is already used` | `if_version_errors_come_in_the_set_order` |
| MCP `if_version`: tool error text without `blt: `, nothing written; right V writes | `mcp_update_checks_the_version`; parity case in `mcp_cli_parity_all_tools` |
| Help syntax, option line, example; README line; role sentence once per role and `--if-version V` in each role; loop README | `help_and_texts_name_if_version` |
| Workflow line | `tests/cli.rs` instruction-line tests (changed text, word for word) |
| `Write:` line | `loop_review_loop` case with `update PROPOSAL --body - --if-version V)` |
| Check under the write lock on the same file text | Code: `src/commands.rs` `cmd_update`: `registry(cwd)` lock, then `load`, then `store::version_of(&l.text)`. Not tested with a race. |
| Basic English of agent texts | Not verified by tool; read by hand |

## Contract notes

- CA1: not done. The owner is the designer and the place is `design.md` (section "Contract audit", point CA1). A developer does not change design documents.

## Checks run

- `cargo fmt`: no change left.
- `cargo clippy -q --all-targets -- -D warnings`: no output.
- `cargo test -q`: all pass (231 in `tests/cli.rs`, 13 unit tests).
- `grep -rn "update.*--body -" src loop README.md SPEC.md | grep -v if-version`: no hit.

## Disputed

Old tests changed because the contract text forces it:
- `every_command_contract` allowed one or two examples in a help page. The design gives three for `update`; the limit is now one to three.
- `loop_review_loop` limited `dev.md` to 350 words and `lead.md` to 250. The role sentence of the contract adds about 50 words to each (dev 344 -> 396, lead 248 -> 300). The limits are now 400 and 310.
- `numbers_follow_the_configured_prefix` and `every_text_argument_by_kind` got the new `version` key and the new text argument. The new argument has only a refused value (empty); a right value depends on the file.

The contract says an invalid `--number` text comes after the version check. The text kind `Number` refuses such a text at parse time, before the lookup, as today (for example `x1`), so that error keeps its place of today and does not depend on `--if-version`. `parse_priority` errors (`-p 9`) come after the check. The test asserts both.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b99
Branch: b99-refuse-a-description-update-over-a-newer-change
Fingerprint: HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff 18008e6a22a2 untracked e69de29bb2d1
