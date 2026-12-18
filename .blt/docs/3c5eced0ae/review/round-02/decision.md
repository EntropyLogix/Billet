# Decision: B198, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Separate the pull request list from the review output (lead-1)

- Change: Say to show the list as printed. Include `Verdict:` and `Next:` only when the command prints them. Keep the separate rule for progress lines.
- Where: `loop/SKILL.md:66-72`.
- Done when: The skill does not ask for review lines from the list form. `loop_receive_lists_open_fork_pull_requests` passes and checks the rows and empty stderr.

### D2 (P2) Give one peak-hours rule (lead-2)

- Change: In each prompt, say cruise skips entries in peak hours or at a usage limit. Say when it waits for a peak to end and that a start still needs a free place. Say once that it stops with `no agent left` if every entry hit a usage limit. Keep `--allow-peak` and the rule for roles already running. Match the shared README text.
- Where: `loop/roles/config.md:60-65`, `loop/roles/navigator.md:175-189`, `loop/README.md:787-795`.
- Done when: All three texts agree with `loop_cruise_peak_hours_waits_for_the_replaced_agent_after_a_usage_limit`, `loop_cruise_stops_when_all_agents_are_limited` and `loop_cruise_peak_hours_after_the_peak_waits_for_a_free_place`. All three tests pass without a change in behavior.

### D3 (P2) Give the next step when save prints no number (lead-3)

- Change: Say to use `load N` after `save` gives a number. For an agent with no session reader, use the open thread and start a new navigator session without `load N`. Keep the refusal and its `Next:`.
- Where: `loop/roles/navigator.md:41-45`.
- Done when: The prompt gives a way to go on in both cases. `loop_navigator_save_refuses_other_agents_and_lists_none` and the save and load tests pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Change how the commands list, wait or save | The tests and save probe show that the commands work. The prompts give the wrong steps. |
| Review the README from end to end | Keep only the shared text in step with the changes in scope. |

## Decided by the person

None. No contract change. Keep the work to the Basic English sweep, matching test text, and the README gates.

## Sources

- `blt show B198`, the round 02 handoff and the round 01 decision.
- Round 02 `audit-lead.md`: lead-1 through lead-3 all need changes. No other auditor report was listed.
