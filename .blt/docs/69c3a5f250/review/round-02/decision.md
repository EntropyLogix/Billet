# Decision: B237, round 02

## Verdict

accepted

## Changes

### D1 (P2) Make the concurrent state-write regression deterministic (lead-1)

- Change: add a gated concurrent state-write regression that fails when the Unix per-directory lock is removed.
- Where: `tests/cli.rs:69730-69788`.
- Proof: the submitted test passes, and the isolated mutant with `let _lock = lock_write_dir(&self.dir)?;` removed fails with `blt-loop: No such file or directory (os error 2)` at `tests/cli.rs:69773`.

### Contract point 1: make the cruise usage-limit order independent of sleep

- Change: replace the timing sleep with the `identity-limit-open` gate.
- Where: `tests/cli.rs:71506-71536`.
- Proof: the target test passes, and the recorded macOS log has three passing runs.

### Contract point 2: serialize concurrent state writes on Unix

- Change: lock state-file parent directories for single and multi-file writes and use the same lock in engine progress and ID writes.
- Where: `src/loop/session_state.rs:231-267,615-623,873-889` and `src/loop/engine.rs:326-331,446-454,1805-1809`.
- Proof: the target test passes, the lock-removal mutant fails, and the full gates pass. Windows code remains under the existing non-Unix branch.

## Rejected points

None.

## Decided by the person

The person approved D1 in round 01. No new contract text or scope decision is needed.

## Sources

- `blt show B237`
- Round 02 `handoff.md`
- Round 01 `audit-lead.md` and `decision.md`
- The commands and mutant run recorded in round 02 `audit-lead.md`
