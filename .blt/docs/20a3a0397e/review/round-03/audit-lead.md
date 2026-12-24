# Audit lead: B294, round 03

Code: matches the handoff. No other auditor reports. Contract notes: none listed, none missing.

## Previous decision (round 02, lead-1)
Done. Read the diff of `src/loop/cruise.rs`, `engine.rs`, `driver.rs`: the told record `told-agent-wait-*` is written only after `Printed::Done`, pruned when the waiting role is gone or the agent differs, cleared in the driver when a wait starts, changes, ends, or a stop/answer clears waits. `due` in `wait_for_reason` uses the same untold reasons. README and navigator role text updated.

## Verified claims
- `cargo test --locked --quiet --test cli loop_cruise_wait`: 35 passed (includes the four new tests: once, again after restart, again after agent change, each role).
- `cargo fmt --check` and `cargo clippy -D warnings`: clean.
- Mutants: not made; the handoff shows the new tests failing before the fix and a mutant (prune call removed) caught by the restart test. Other points are checked by the test run above.
- Files, parallel loops, long histories, other OS: not used here, because the change only reads and writes small `engine` progress lines through the existing helpers.
- Run stopped in the middle: told record is written after the print, so a failed print tells again (at-least-once). Fine for the contract.

## Verdict

accepted

## Findings
None.

## Not verified
Full suite not rerun by me; the handoff reports one pass (after a known `ExecutableFileBusy` flake in two unrelated tests that passed alone).
