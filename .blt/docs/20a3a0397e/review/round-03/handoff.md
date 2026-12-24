# Handoff: B294, round 03

## Summary

Fixed lead-1 from the round-02 decision and the navigator note of round 02.
`cruise --wait` now tells an agent wait reason once for one waiting time of a
role and agent. It tells it again only when the role stops waiting and waits
anew, or its agent changes. The role still stays waiting, and no stop is
written.

## Changes

- `src/loop/cruise.rs`: `agent_wait_reasons` reads the waiting roles and the
  told records in each issue state. `prune_told_agent_waits` clears a told
  record when its waiting role is gone or waits for another agent.
  `agent_wait_reasons` skips a role and agent that are already told.
  `mark_agent_wait_reasons_told` writes the told record only after
  `print_peeked_in_run` returns `Printed::Done`. The `due` check in
  `wait_for_reason` uses the same untold reasons.
- `src/loop/engine.rs`: new key prefix `told-agent-wait-`, key helper,
  `clear_progress_value`, and `cleared_waits` removes told records with the
  waiting keys.
- `src/loop/engine/driver.rs`: clears told records when a role stops waiting,
  starts, or starts a new waiting time.
- `loop/README.md`, `loop/roles/navigator.md`: say the agent wait reason comes
  once for one waiting time, and again when the role waits anew or its agent
  changes.
- `tests/snapshots/loop/navigate/place/expected.json`,
  `tests/snapshots/loop/navigate/start/expected.json`: updated for the
  navigator text.
- `tests/cli.rs`: four new tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| lead-1: same agent reason returns only once for one waiting time | `tests/cli.rs:87955` `loop_cruise_wait_tells_agent_reason_once_for_one_waiting_time`: first `cruise --wait` starts with `Reason: no running session of agent claude`; second starts with `Reason: wake` and has no agent reason. Passes. |
| lead-1 case: role stops waiting and waits anew | `tests/cli.rs:87985` `loop_cruise_wait_tells_agent_reason_again_after_wait_restarts`: after the told reason, the waiting line is cleared; the next wait gives `Reason: wake`; after the role waits for `claude` again, the next wait gives the agent reason again. Passes. |
| lead-1 case: agent changes | `tests/cli.rs:88027` `loop_cruise_wait_tells_agent_reason_again_after_agent_changes`: after the reason for `claude`, the waiting agent becomes `codex`; the next wait starts with `Reason: no running session of agent codex`. Passes. |
| lead-1 case: record for each role and agent | `tests/cli.rs:88065` `loop_cruise_wait_tells_agent_reason_for_each_waiting_role`: `dev` and `lead` wait for `claude`; the first wait tells once and records both; clearing only the `dev` wait stays quiet while `lead` still waits; restarting `dev` gives the reason again. Passes. |
| lead-1: new test fails without the fix | Before the code change, `cargo test --locked --test cli loop_cruise_wait_tells_agent_reason -- --nocapture` gave 2 passed, 2 failed: `loop_cruise_wait_tells_agent_reason_once_for_one_waiting_time` at `tests/cli.rs:87977` got `Reason: no running session of agent claude` instead of `Reason: wake`; `loop_cruise_wait_tells_agent_reason_for_each_waiting_role` at `tests/cli.rs:88095` got the same wrong reason. |
| lead-1: restart test fails without the record clear | Mutant: remove the `prune_told_agent_waits(&state, &waiting, &told);` call at `src/loop/cruise.rs:467`; `cargo test --locked --test cli loop_cruise_wait_tells_agent_reason_again_after_wait_restarts -- --nocapture` failed at `tests/cli.rs:88018` with `Reason: wake. Nothing needs an answer...` instead of the agent reason. Restored the call; the test passed. |
| Wait with no running session returns a reason and no stop | `tests/cli.rs:87921`, `:87955`; code adds a reason only in `return_reasons`; no stop write. Passes. |
| Cannot count stays as before | `tests/cli.rs:87888`; passes. Unit cases in `src/loop/session_state.rs`. |
| Busy agent and no session limit stay quiet | `tests/cli.rs:88110`, `:88150`; both pass. |
| Docs and snapshots | `cargo test --locked --test loop_prompts --quiet` passed 23 tests. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo test --locked --quiet` passed on the second full run: 14 lib tests, 164 blt-loop tests, 1085 CLI tests (1 ignored), 23 prompt tests.
- The first full run had two `ExecutableFileBusy` failures at `tests/cli.rs:89016` in `loop_engine_cruise_closer_commits_after_install` and `loop_engine_cruise_takes_result_of_role_that_ran_during_install`. Both passed alone, and the next full run passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b294
Branch: b294-tell-the-navigator-when-a-role-waits-for-an-agent-that-nobody-uses
Fingerprint: HEAD dae83066aabdb7133a518343d9084425408d1176 diff e71f39288635 untracked e69de29bb2d1
Change: 97fc81395412ed3c4db4715468d3b26b88087b5a
Change base: dae83066aabdb7133a518343d9084425408d1176
Change tree: 5111561292f5f785c50632e61f94125a2888e767
