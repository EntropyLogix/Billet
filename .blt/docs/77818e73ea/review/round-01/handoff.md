# Handoff: B172, round 01

## Summary

Added `blt-loop navigate cruise ID... [--profile NAME]`: it runs issues in order through the developer, fingerprint check, lead audit and closer, stops before a designer, architect or contract audit step, and stops after a `changes needed` decision with verdict, change counts, decision path and `Next:`. After `accepted` it closes the issue before taking the next ID. Profile roles and agent fields accept ordered lists; cruise retries the next agent after a usage limit message when the role is not done, and stops with the role and agents tried when none is left.

## Changes

- `src/loop/cruise.rs`: new cruise command, profile list selection, usage limit check, fingerprint check, stop output, session waiting and summary lines.
- `src/loop/navigate.rs`, `src/loop/main.rs`: dispatch `navigate cruise`, usage text, module registration.
- `src/loop/config.rs`: validate role entry lists and agent name lists, expand them into ordered profile rows.
- `src/loop/session.rs`: shared launch helper, cruise role start and wait helpers, `Form::Cruise`.
- `src/loop/status.rs`: classify the next status step.
- `src/loop/text.rs`: usage line for `navigate cruise`.
- `loop/README.md`, `loop/roles/navigator.md`: Basic English cruise docs and neutral examples.
- `tests/cli.rs`: cruise tests with agent shims, usage limit and config assertions; config unit tests; snapshot updates for navigator role text and usage.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| New `navigate cruise ID... [--profile NAME]` command | `src/loop/cruise.rs:383`, `src/loop/navigate.rs:20`, `tests/cli.rs:12470`; usage refusal test passed. |
| Stop before designer, architect or contract audit with `Next:` | `tests/cli.rs:12470` `loop_cruise_stops_before_designer_architect_or_contract_audit`; asserts exact `Next:` for all three and no agent call. |
| Run developer, then check handoff/worktree fingerprint | `tests/cli.rs:12237` runs dev then lead through matching fingerprint; `tests/cli.rs:12420` `loop_cruise_stops_on_a_fingerprint_mismatch` asserts `Fingerprint mismatch`, handoff/worktree lines, `Next:` and no lead step; `src/loop/cruise.rs:320`. |
| `changes needed` stop prints verdict, counts, decision path, `Next:`; later run goes on | `tests/cli.rs:12237` `loop_cruise_stops_after_changes_needed_and_goes_on`; asserts `Verdict: changes needed, 2 changes (P1: 1, P2: 1)`, `Decision:` path, `Next: read ... then run ... again`, status `claimed`, then round 02 dev/lead/closer and status `closed`. |
| `accepted` runs closer, waits for closed, then next ID | `tests/cli.rs:12314` `loop_cruise_accepts_closes_and_takes_the_next_issue`; asserts both closed and first closer before second dev. |
| Role list fallback after usage limit | `tests/cli.rs:12355` `loop_cruise_uses_the_next_agent_after_a_usage_limit`; claude shim prints usage limit, codex shim writes handoff, issue closes. |
| All agents limited stop with role, tried agents and `Next:` | `tests/cli.rs:12386` `loop_cruise_stops_when_all_agents_are_limited`; asserts both step lines, `Stop: dev round 01: no agent left; agents tried: claude, codex` and `Next:`. |
| Profile role and agent lists validate and expand in order | `src/loop/config.rs:997` `role_and_agent_lists_expand_in_order`, `src/loop/config.rs:1021` `empty_role_list_is_refused`; `config --show` assertion in `tests/cli.rs:12237` passed. |
| One output line per step; logs in loop state folder | `src/loop/cruise.rs:42`; `tests/cli.rs:12237` asserts `Step:` lines and state `sessions/01/log`, `sessions/02/log`, with no review log in the repository. |
| Same command goes on after a stop | `tests/cli.rs:12237` runs the same `navigate cruise` call after the `changes needed` stop and closes the issue. |
| No decision, handoff or contract change; no commit or push by cruise | `src/loop/cruise.rs` writes no repository file; `fs::write`/`File::create`/`OpenOptions` absent in `src/loop/cruise.rs`; session worker and closer keep existing behavior. |
| `blt-loop work` works as before | Full `cargo test --locked` passed, including existing work, session and snapshot tests. |
| README Navigator section and navigator role text | `loop/README.md:619`, `loop/roles/navigator.md:104`; `loop_navigator_role_text_and_docs` and snapshot cases passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet`: passed (49 + 14 + 582 + 23 tests; 1 ignored in cli).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b172
Branch: b172-add-blt-loop-navigate-cruise-run-issues-with-a-stop-for-the-navigator-after-each-lead-decision
Fingerprint: HEAD ff328a999ebca7c431507fa80d17c232eea8d1e9 diff 46b0f4a8ca78 untracked a773e268ceb0
