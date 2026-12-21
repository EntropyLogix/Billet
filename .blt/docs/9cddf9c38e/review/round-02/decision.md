# Decision: B240, round 02

## Verdict

accepted

## Changes

### D1 (P2) Verify the macOS failure mode

- Place: `tests/cli.rs:23521-23534` and the round-02 handoff evidence.
- Exact change: shut down the test stream write side before dropping its peer, then keep the failed first command, unchanged end and offset, and successful retry assertions. The assertion message uses debug formatting so non-printing stderr bytes are visible.
- Proof: the source diff contains the shutdown call and no sleep. The inherited-peer probe gives `Ok(())` without shutdown and `BrokenPipe` after shutdown. The focused test and full Linux gates pass. The recorded billet-mac full-suite log shows the target test and all groups passing, with 963 passed and 1 ignored.

## Rejected points

- No production-code change. `finish_cruise_end` already writes and flushes output before the offset, and the failure is caused by the macOS test descriptor setup.
- No assertion-text change beyond `{:?}`. It only exposes non-printing stderr bytes.

## Contract points

- The cause is named and supported by the inherited-peer probe and failure log.
- The test makes the failed output write deterministic without a sleep.
- The test passes in the recorded full billet-mac suite and in the Linux suite.
- README gates pass.
- No contract text changed in this round.

## Sources

- B240 contract from `blt show B240`.
- Round-02 handoff.
- Round-01 lead audit and decision.
- Navigator note on B240 dated 2026-12-21 07:00:55 UTC.
