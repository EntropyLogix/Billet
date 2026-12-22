# Decision: B248, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Keep a wait from ending a live start

- Change: Make the start and wait paths agree on who owns the incomplete session. Do not write its exit, end time or report while the launcher or worker is still starting it. Still report an abandoned start with `Next:`.
- Where: `src/loop/session.rs` (launch and manual wait), `src/loop/session/worker.rs` (PID and exit).
- Done when: With a worker stopped just before it saves `pid`, a concurrent manual wait does not mark it failed. When let go, a worker that exits 0 is reported once as exit 0. An info-only folder with no live start still gives a failed result and `Next:`.

### D2 (P1) Do not use a log or a file error as proof of life

- Change: Use a checked live process for `running`. Handle a missing or unreadable PID without keeping a dead role active, even if the session has a log.
- Where: `src/loop/session_state.rs` (live test); callers in `src/loop/session.rs` and `src/loop/cruise.rs`.
- Done when: A dead session with an empty log, a log with text, or a `pid` directory does not keep manual wait or cruise in `running`. A live PID still gives a running state.

### D3 (P1) Recover a failed start before launching again

- Change: Do not mark a failed start as handled before its stop is saved. On the next driver run, handle any recorded start failure that has no saved stop before choosing a role. Do not start it again without the answer `again`.
- Where: `src/loop/session.rs` (failed launch cleanup); `src/loop/engine/driver.rs` (launch and completion).
- Done when: After a spawn failure, force the stop write to fail, then restore it and restart. Wait shows the original failed stop with `Log: none` and `Next:`. No new session or agent call appears before an answer.

### D4 (P1) Distinguish a pending engine from a live role

- Change: On timeout, do not print `running` for an engine wait with no live role. Keep a `Next:` line that lets the person wait for the driver or act on a saved stop.
- Where: `src/loop/engine.rs` (engine wait fallbacks).
- Done when: With an info-only orphan and a held issue lock, `session wait ID --timeout 0` does not say `running`. After release, wait reports the failure and its answer choices. A live role still reports running.

### D5 (P2) Test a real failed start and its saved state

- Change: Add a regression test that makes the real launcher fail after `info` and before `pid` and `log`. Check the saved failure before a wait can repair the state.
- Where: `tests/cli.rs` (work engine start); `src/loop/session.rs` (launch failure).
- Done when: The test proves the role did not run, its failed exit and end record exist, and wait reports failure with `Next:`. The test fails if the launcher stops saving the failure after `info`.

### D6 (P2) Test the cruise table before the driver writes a stop

- Change: Test the cruise row with `last-role`, `last-round` and `last-agent` from old progress, no live worker and no saved stop.
- Where: `tests/cli.rs` (cruise); `src/loop/cruise.rs` (table fallback).
- Done when: The test checks the row before a stop can hide it, and fails if the old progress is shown as `running`.

## Rejected points

| Point | Reason |
| --- | --- |
| Treat an old log as proof of life | A log can remain when no worker is live; the contract requires a live process. |
| Name the original EntropyFX trigger as an update or concurrent cruise | The probes confirm how the hang happened, not what caused that launch to fail. |

## Decided by the person

No new decisions or contract changes. Keep the start-failure and live-process rules in B248. The existing info-only tests stay in scope, and the full suite must still pass.

## Sources

- `audit-lead.md`: `lead-1` through `lead-6` are accepted as D1 through D6, in the same order.
- `handoff.md`: the basic info-only case and the test gates were confirmed. No other audit report was used.
