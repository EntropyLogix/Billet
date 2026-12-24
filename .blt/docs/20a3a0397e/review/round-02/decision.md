# Decision: B294, round 02

## Verdict

changes needed

No contract point was changed by a person. The navigator note of round 02 is part of the work and is not done.

## Changes

- lead-1: in `src/loop/cruise.rs`, keep a record of the told agent reasons for each role and agent in the run state. `agent_wait_reasons` returns a reason only when it is not yet told for this waiting time. The record clears when the role stops waiting for that agent, and a new agent is a new reason. The `due` check in `wait_for_reason` follows the same rule. Proof: a test in `tests/cli.rs` with two `cruise --wait` one after the other on a stuck role: the first returns the agent reason, the second has none. A second test: the role stops waiting and waits anew, then the reason returns. Update `loop/README.md` and `loop/roles/navigator.md` to say the reason comes once.

## Rejected

None.
