# Handoff: B189, round 01

## Summary

Add the work contract before the first cruise: navigator start reports whether the notes have chapter `cruise`; navigator role text and `loop/README.md` describe the interview, the eight questions, decisions with `--replaces`, and acting within them at stops.

## Changes

- `src/loop/navigate.rs`: start prints `Work contract: chapter cruise` when the notes have chapter `cruise`; else `Work contract: none; run the interview before the first cruise`.
- `loop/roles/navigator.md`: add `## Work contract` with the eight questions word for word, chapter `cruise` decisions, `--replaces`, and use at cruise stops; remove the old B189 placeholder.
- `loop/README.md`: Navigator section describes the contract, questions, start lines, and stop behavior.
- `tests/cli.rs`: extend the role/doc test with the questions and start-line checks; add a start test without and with chapter `cruise`, and with another chapter.
- `tests/snapshots/loop/navigate/start/expected.json`, `tests/snapshots/loop/navigate/place/expected.json`: updated start header and rendered role text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Start with no `cruise` chapter tells to run the interview before the first cruise | `tests/cli.rs:48293` `loop_navigator_start_tells_to_interview_without_work_contract` asserts `Work contract: none; run the interview before the first cruise` before `make`, after `make`, and with chapter `other`; passed. |
| Start with the `cruise` chapter does not ask for the interview | Same test creates chapter `cruise`, asserts `Work contract: chapter cruise` and no `run the interview before the first cruise` in the start header; passed. |
| Role text has the eight questions word for word and the contract rules | `tests/cli.rs:48109` `loop_navigator_role_text_and_docs` asserts the intro, all eight questions, chapter `cruise`, `--replaces N`, and stop rule; `blt show B189` question lines found 8 of 8 in role and README; passed. |
| `loop/README.md` Navigator says the contract rules | `tests/cli.rs:48109` asserts all eight questions, chapter `cruise`, `--replaces`, both `Work contract:` start lines, and stop rule in `loop/README.md`; passed. |
| Navigator start and place snapshots match the new text | `cargo test --locked --quiet --test loop_prompts`: 23 passed. |
| Gates from README | `cargo fmt --all -- --check`: pass; `cargo clippy --locked --all-targets -- -D warnings`: pass; `cargo test --locked --quiet`: 14, 63, 739, 23 passed, 1 ignored; `cargo +1.89 test --locked --quiet`: same counts, pass. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: 840 tests, 839 passed, 1 ignored.
- `cargo +1.89 test --locked --quiet`: 840 tests, 839 passed, 1 ignored.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b189
Branch: b189-agree-a-work-contract-with-the-person-before-the-first-cruise
Fingerprint: HEAD 029422be65285236c9e3de488532cd9aa56accfb diff 971d2c9ad1dd untracked e69de29bb2d1
