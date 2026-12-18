# Decision: B197, round 02

## Verdict

changes needed

## Changes

### D1 (P3) Name the gate in the remaining role lists (lead-1)

- Change: Add `gate` to the unknown role refusal in `session` (`use design, arch, dev, audit, gate, or close`), to the role list in `loop/roles/invoke-off.md`, and to the stats record sources list in `loop/README.md`; update the tests and snapshots that pin those texts.
- Where: `src/loop/session.rs:674`, `loop/roles/invoke-off.md:7`, `loop/README.md:423`, `tests/cli.rs:16837`, `tests/cli.rs:16932`, `tests/cli.rs:25143`.
- Done when: `blt-loop session one ID bogus` lists `gate`; `blt-loop invoke` with no loop file lists `gate` in the invoke-off rules; `loop/README.md` Stats paragraph lists the gate; the tests and snapshots pass.

### D2 (P3) Make status main's accepted gate check agree with the issue state (lead-2)

- Change: Run the accepted gate report check in `blt-loop status ID` main only for an issue in review, as accept, close, the lead, extra auditors and the engine do (or make the refusal Next work in the claimed state). Add a test where a claimed issue after `blt rework` has an accepted gate report in the last review round and `blt-loop status ID` does not refuse with an unreachable gate repair Next.
- Where: `src/loop/status.rs:1410`; `tests/cli.rs` (`loop_gate_audit_and_status` or a new case).
- Done when: a test with a `claimed` issue whose `review/round-01/audit-gate.md` has verdict `accepted` and `issue.rounds == 1` shows `blt-loop status ID` succeeds (or refuses naming a Next that works); the test fails on the current code (status exits 2 with `Next: blt-loop audit ID --gate (the gate repairs .../round-01/audit-gate.md)` while `audit ID --gate` refuses `ID is claimed`).

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

No person reply was possible in this automated session. I report lead-1 and lead-2 as in scope of the round-02 fixes; no contract or scope point changes; the contract is not changed.

## Sources

- `.blt/docs/11a9f1496a/review/round-02/audit-lead.md` (lead, changes needed, 2 findings: P3: 2). No other auditor reports in this round.
- `.blt/docs/11a9f1496a/review/round-02/handoff.md`
- lead-1: D1. lead-2: D2.
