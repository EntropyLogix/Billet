# Decision: B233, round 01

## Verdict

accepted

## Changes

### D1 Devin usage-limit recognition

- Change: recognize `Error: Agent error: Reached free model rate limit` in `src/loop/usage.rs`.
- Proof: the parser test passed, and the recognition mutant was killed.

### D2 Reset-time parsing

- Change: read reset times from minutes, seconds, and `HH:MM UTC` text and carry the optional timestamp in `UsageLimit`.
- Proof: the reset parser test passed for all forms and for no reset. The duration mutant was killed.

### D3 Limited-entry scheduling

- Change: store the reset timestamp for a used entry, select the next available entry, wait for the earliest future reset, and allow the entry again after reset in `src/loop/engine/driver.rs`.
- Proof: both Devin CLI scenarios passed. Selection and reset-wait mutants were killed. The restart test observed two Devin starts.

### D4 Tests and documentation

- Change: add CLI and parser coverage and update README, role guidance, and snapshots.
- Proof: the full test suite, both clippy targets, formatting, and diff checks passed.

## Rejected points

None.

No contract point changed by a person's decision in this session. The approved B233 contract is satisfied as written.
