# Decision: B294, round 01

## Verdict

changes needed

The person was not reachable in this session. No contract point was changed. Advice for the person: the two items in "Not verified" of `audit-lead.md` (re-entry at once, one false return in a race) fit the contract line "message alone is enough"; the person may accept them or ask for a limit.

## Changes

- lead-2: in `tests/cli.rs`, add a test next to `loop_cruise_wait_stays_quiet_for_a_busy_agent`. A role waits for an agent (`engine` line `waiting-agent-dev-01=claude`) and the profile has no `sessions` limit for that agent. `cruise --wait` returns no agent reason. Proof: the test passes; with the `limits.limit(&agent).is_none()` condition dropped in `agent_wait_reasons` it fails.

## Rejected

None.
