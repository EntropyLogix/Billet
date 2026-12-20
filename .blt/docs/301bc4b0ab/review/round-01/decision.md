# Decision: B227, round 01

## Verdict

accepted

## Changes

- C1, `src/loop/receive/audit.rs:542-571`: unwrap the first role entry when a lead or extra role is a list, resolve a named role entry, then select the first string from an `agent` list. Proof: `loop_receive_uses_first_entry_and_agent_from_audit_lists` passed for object lists, named entries and single entries. This completes the contract point that `receive` takes the first role entry and first agent.
- C2, `tests/cli.rs:70963-71133`: add four receive audit-only cases for object lists, named entries, an agent list on single entries and unchanged single entries. Proof: the test passed, including exit code, accepted verdict, call order, role text, model and effort arguments.

Both changed contract points are covered by the person's approved issue text. Named-agent lookup from B226 remains covered by the existing test and the new cases. The out-of-scope usage-limit fallback was not changed.

## Rejected points

None. No audit report had findings, and no contract notes were listed in the handoff.

## Gates

`cargo fmt --all -- --check`, native and Windows-target Clippy with `-D warnings`, the targeted test, and the full `cargo test --quiet --locked` suite passed.
