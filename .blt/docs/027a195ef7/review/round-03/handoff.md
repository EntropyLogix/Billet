# Handoff: B189, round 03

## Summary

Fix round-02 finding D1: the cruise rule now agrees with the work contract.

## Changes

- `loop/roles/navigator.md`: the cruise rule says it is about the command, not what the navigator may do, and that a decision in chapter `cruise` counts as the person's permission for the contract changes, commits and pushes that it covers; without such a decision, this rule stays as now.
- `loop/README.md`: the cruise paragraph has the same changed rule.
- `tests/cli.rs`: `loop_navigator_role_text_and_docs` checks the changed rule in the role text and README.
- `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/loop/navigate/start/expected.json`: updated rendered role text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: old rule follows the work contract | `loop/roles/navigator.md:164-169`, `loop/README.md:700-704`; `tests/cli.rs:48185-48190` and `:48313` assert the changed rule in role text and README; `cargo test --locked --quiet --test cli loop_navigator_role_text_and_docs`: 1 passed. |
| Snapshots with role text | `cargo test --locked --quiet --test loop_prompts`: 23 passed, including the snapshot cases. |
| Start with no `cruise` chapter tells to interview | `tests/cli.rs:48324` `loop_navigator_start_tells_to_interview_without_work_contract`; code unchanged in round 03 (`src/loop/navigate.rs:1325-1335`). |
| Role text and README have the question list and contract text | Question lines compared with `blt show B189`: role 8 of 8, README 8 of 8; `loop_shows_people_only_the_usage_forms`: 1 passed. |
| Gates from README | `cargo fmt --all -- --check`: pass; `cargo clippy --locked --all-targets -- -D warnings`: pass; full test runs see `Checks run`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet`: lib 14 passed; bin 63 passed; `cli`: 737 passed, 3 failed, 1 ignored; the 3 failures are timeouts under system load average 112-180: `loop_engine_auditors_after_preparation_and_first_part`, `loop_engine_closer_waits_for_close_lock`, `loop_receive_replaces_old_renumber`. New run with `-- --test-threads=8`: `cli` 737 passed, 3 failed, 1 ignored; the third failure changed to `loop_engine_stop_removes_id_and_modes_refuse_live_runs`. Each failed test passed alone at least once in this session; the failures are short waits (`BLT_LOOP_WAIT` 1-2 s) in engine tests from code this change does not touch.
- `cargo +1.89 test --locked --quiet`: `cli` 726 passed, 14 failed, 1 ignored; all 14 failures are `loop_engine_*` timing tests under the same load. Engine code is not changed in this round.
- `cargo test --locked --quiet --test loop_prompts`: 23 passed, including the snapshot cases.
- Targeted: `loop_navigator_role_text_and_docs`: 1 passed; `loop_shows_people_only_the_usage_forms`: 1 passed; `loop_navigator_start_tells_to_interview_without_work_contract` passed in the full `cli` runs.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b189
Branch: b189-agree-a-work-contract-with-the-person-before-the-first-cruise
Fingerprint: HEAD 029422be65285236c9e3de488532cd9aa56accfb diff 3741674246d0 untracked e69de29bb2d1
Change: 153d617b98a8a81d50e32018bcffea7605b929f4
Change base: 029422be65285236c9e3de488532cd9aa56accfb
Change tree: 7f7863c71f228fa0f17f30661fb7f910024e564c
