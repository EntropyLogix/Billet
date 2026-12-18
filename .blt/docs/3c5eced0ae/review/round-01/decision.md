# Decision: B198, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Name the progress lines only where they exist (lead-1)

- Change: Keep the one-line notice for long commands. Tell the agent to read progress lines when a command prints them. Do not promise them for `receive` with no number.
- Where: `loop/SKILL.md:58-61`.
- Done when: The skill agrees with both the pull request list output and the commands that print progress. `loop_receive_lists_open_fork_pull_requests` passes.

### D2 (P2) Use one name for the gate auditor (lead-2)

- Change: Use `gate auditor` when naming the role in the skill and the refusal and repair text. Do not rename the `gate` key, command values, audit or report.
- Where: `loop/SKILL.md:3`, `src/loop/status.rs:825,1125`, `src/loop/engine/driver.rs:1405`, and tests of those lines.
- Done when: Compare those lines with the role prompt and help. `loop_gate_audit_and_status` and `loop_engine_gate_refuses_accepted_report` pass.

### D3 (P2) Tell when cruise waits and when it stops (lead-3)

- Change: Say that cruise waits for peak hours to end if an entry can still run after the peak. If every entry has hit a usage limit, it stops with `no agent left`. Keep the other rules for peak hours.
- Where: `loop/roles/navigator.md:175-188`.
- Done when: A reader gets one result for each case, as checked by `loop_cruise_stops_when_all_agents_are_limited` and `loop_cruise_peak_hours_waits_for_the_replaced_agent_after_a_usage_limit`.

### D4 (P2) Say the next save step once (lead-4)

- Change: Give the reason in the refusal. Leave the advice to put state in a thread to `Next:`. Keep the commands on that line.
- Where: `src/loop/navigate/save.rs:2133-2143`, its test, and `loop/README.md:854-856`.
- Done when: `blt-loop navigate save` run as OpenCode exits 2 and gives the reason and one next step. `loop_navigator_save_refuses_other_agents_and_lists_none` passes.

### D5 (P2) Name the stops the supervisor answers (lead-5)

- Change: Make `preparation` and `auditors` clear as the two named stops. Say that the supervisor asks the person at other stops.
- Where: `src/loop/work.rs:422` and its output tests and snapshots.
- Done when: The work header agrees with the supervisor role text and `loop_work_without_a_loop_file` passes.

### D6 (P2) Name the auditors key and its choices (lead-6)

- Change: Say that the only key for this stop is `auditors`, with `lead` or `extra` as its value. Keep the `Next:` line and the command rules.
- Where: `src/loop/answer.rs:258` and the matching tests in `tests/cli.rs`.
- Done when: `loop_engine_preparation_stops_and_answers` passes and the refusal does not read as a request for a blank value.

## Rejected points

| Point | Reason |
| --- | --- |
| Drop the matching README edits | Keep shared text in step. Do not take on a review of unrelated README text. |
| Change code to fix the test failures seen once | Both full test suites passed on this tree. No link to the text edits was found. Keep test repair outside B198. |

## Decided by the person

None. No change to the contract. Finish the Basic English sweep and matching test text; keep behavior and pass the README gates.

## Sources

- `blt show B198` and `handoff.md` in this round.
- `audit-lead.md`, findings lead-1 through lead-6. All six need changes. No other auditor report was listed.
