# Decision: B241, round 01

## Verdict

accepted

## Changes

### D1 (contract behavior, tests/cli.rs:2984-2987)

- Change: call `a.shutdown(std::net::Shutdown::Write).unwrap()` before `drop(b)` in `broken_pipe_stdout_exits_zero`, so stdout reports `BrokenPipe` even when another process keeps the peer open.
- Proof: the diff contains the call in the required order. The target test passed five times, the Rust socket probe observed `BrokenPipe`, and all repository gates and the full test suite passed.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No findings. |

## Decided by the person

No contract or scope point needs a decision. The advice is to accept the test-only change. The contract is unchanged.

## Sources

- `blt show B241`
- `.blt/docs/2f674c39db/review/round-01/handoff.md`
- `.blt/docs/2f674c39db/review/round-01/audit-lead.md`
- No other auditor reports were present.

