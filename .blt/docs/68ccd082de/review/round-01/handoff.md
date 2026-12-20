# Handoff: B210, round 01

## Summary

Add `--by navigator` to `blt-loop accept`, so the note and decision name
the navigator. Update the navigator accept rule and its exact wording for
point 9, and align the usage, `loop/README.md`, `loop/SKILL.md` and the
navigator text.

## Changes

- `src/loop/accept.rs`: add `--by navigator`, record the caller in the note
  prefix and the no-audit decision heading and text. Default stays `person`.
- `src/loop/help.rs`, `src/loop/text.rs`: show `[--by navigator]` in usage.
- `loop/roles/navigator.md`: use `--by navigator`, put the allowing
  `cruise` decision in `--reason`, and make point 9 exact.
- `loop/README.md`, `loop/SKILL.md`: describe the flag and make point 9
  exact with the same words.
- `tests/cli.rs` and snapshots: cover person and navigator with and
  without `--no-audit`, bad `--by` values, and updated texts.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `--by navigator`: note and decision name navigator | `tests/cli.rs:54845` `loop_accept_by_navigator_names_the_navigator_in_note_and_decision`: decision heading is `## Decided by the navigator`, body is `The navigator accepted this round with no audit: cruise.accept 12`, note has `navigator: accepted round 01 with no audit: cruise.accept 12` and no `person: accepted`. The second case checks the round 02 note and unchanged round 01 decision without `--no-audit`; the third checks the round 02 navigator decision with `--no-audit`. |
| Default without `--by`: person text stays | `tests/cli.rs:54800` `loop_accept_without_audit_closes_round_one` checks the exact person decision and note with `--no-audit`. `tests/cli.rs:55255` `loop_accept_change_after_partial_commit_without_audit` checks the round 02 person decision. `tests/cli.rs:54946` `loop_accept_round_without_tree_goes_to_lead` checks the person note without `--no-audit`. `tests/cli.rs:55151` `accept_partial_commit_checks` checks the person note after code changed without `--no-audit`. |
| Bad `--by` values refuse with the new usage | `tests/cli.rs:54541` `loop_accept_refusals_leave_files_unchanged` adds `--by` alone, `--by person`, two `--by navigator` flags, and `--reason --by`; all leave files unchanged and show `usage: blt-loop accept ID --reason TEXT [--no-audit] [--by navigator]`. |
| Finding `navigator-1` case group: accept records the caller | Cases: person and navigator, with and without `--no-audit`, round 01 and round 02. Tests at `tests/cli.rs:54800`, `54845`, `54946`, `55151`, and `55255`. |
| Finding `navigator-2` case group: navigator reason names the decision | `loop/roles/navigator.md:146-149` uses `--by navigator` and says to put the decision in chapter `cruise` that allows it in `--reason` (example `cruise.accept 12`). `tests/cli.rs:51846` `loop_navigator_role_text_and_docs` and `tests/loop_prompts.rs` `loop_prompts` check the role text and snapshots. |
| Finding `navigator-3` case group: point 9 says which changes | `loop/roles/navigator.md:131` and `loop/README.md:833` both say `only when the changes of the last lead decision are P2 or lower`. `tests/cli.rs:51846` checks both exact lines. |
| Usage, README, SKILL and navigator text agree | Usage: `src/loop/text.rs:13`, `src/loop/help.rs:65`, `src/loop/accept.rs:9`. Docs: `loop/README.md:60-66,833,839-842`, `loop/SKILL.md:3-4,63-67`, `loop/roles/navigator.md:131,146-149`. Tests: `tests/cli.rs:27402` `loop_shows_people_only_the_usage_forms`, `tests/cli.rs:51846` `loop_navigator_role_text_and_docs`, and `tests/loop_prompts.rs` `loop_prompts` passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked`: passed (931 tests, 930 passed, 1 ignored).
- `cargo +1.89 test --locked`: passed (931 tests, 930 passed, 1 ignored).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b210
Branch: b210-record-who-ran-blt-loop-accept-and-make-the-navigator-accept-rule-exact
Fingerprint: HEAD 2e695e57650943ed40459cad34f3ac03db5cbb2e diff 80e6a991057a untracked e69de29bb2d1
Change: 2fbd15fe33907e45e2eb2300f39481a77e98f7d7
Change base: 2e695e57650943ed40459cad34f3ac03db5cbb2e
Change tree: ff4769c6edd9b79b4582c7f4c8fa6753935a685c
