# Handoff: B189, round 02

## Summary

Fix round-01 findings: the old pass-answer and commit rules now follow chapter `cruise` decisions; the work contract section makes the topic before `decide`; README question 2 matches the contract line.

## Changes

- `loop/roles/navigator.md`: the pass-answer rule and the commit rule say that a decision in chapter `cruise` counts as the person's agreement or request for what it covers, and without such a decision the rule stays as now; `## Work contract` names `{{LOOP}} navigate topic cruise.TOPIC TEXT` before `{{LOOP}} navigate decide cruise.TOPIC TEXT`.
- `loop/README.md`: question 2 has backticks around `blt-loop audit ID --gate`.
- `tests/cli.rs`: `loop_navigator_role_text_and_docs` checks both changed rules, the topic command before `decide`, and all 8 questions as whole lines in the role text and README; new `loop_navigator_work_contract_commands_work_in_order` runs `make`, `chapter`, `topic`, `decide`, `decide --replaces` with exit code 0; `loop_shows_people_only_the_usage_forms` allows the planned `audit ID --gate` form quoted from the contract (B197 adds that command).
- `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/loop/navigate/start/expected.json`: updated rendered role text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: old rules follow chapter `cruise` decisions | `loop/roles/navigator.md:34`, `:179`; `tests/cli.rs:48175`, `:48181` assert both changed rules; `cargo test --locked --quiet --test cli loop_navigator_role_text_and_docs`: 1 passed. |
| D2: topic command before `decide` | `loop/roles/navigator.md:130-135`; `tests/cli.rs:48192-48199` checks topic command and its order before decide; `tests/cli.rs:48356` `loop_navigator_work_contract_commands_work_in_order` runs the commands in a new project with exit code 0; passed. |
| D3: README question 2 matches contract, 8 of 8 whole lines | `loop/README.md:715`; script compared `blt show B189` question lines: README 8 of 8 whole lines, role 8 of 8 whole lines; `tests/cli.rs:48165-48173` checks whole lines; `loop_navigator_role_text_and_docs`: 1 passed; `loop_shows_people_only_the_usage_forms`: 1 passed. |
| Start with no `cruise` chapter tells to run the interview before first cruise | `tests/cli.rs:48317` `loop_navigator_start_tells_to_interview_without_work_contract`: passed. |
| Start with `cruise` chapter does not tell to interview | Same test at `tests/cli.rs:48317`: passed; `src/loop/navigate.rs` prints `Work contract: chapter cruise`. |
| Role text has the question list word for word | `loop/roles/navigator.md:115-126`; `tests/cli.rs:48154-48173`; `loop_navigator_role_text_and_docs`: passed. |
| Snapshots with role text | `cargo test --locked --quiet --test loop_prompts`: 23 passed. |
| Gates from README | `cargo fmt --all -- --check`: pass; `cargo clippy --locked --all-targets -- -D warnings`: pass; `cargo test --locked --quiet`: 14, 63, 740 passed and 1 ignored, 23 passed; `cargo +1.89 test --locked --quiet`: same counts, pass. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: 841 tests, 840 passed, 1 ignored.
- `cargo +1.89 test --locked --quiet`: 841 tests, 840 passed, 1 ignored.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b189
Branch: b189-agree-a-work-contract-with-the-person-before-the-first-cruise
Fingerprint: HEAD 029422be65285236c9e3de488532cd9aa56accfb diff fd11b3e5725b untracked e69de29bb2d1
