# Decision: B197, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Show the gate accepted refusal in work and cruise without a gate key (lead-1)

- Change: When the current round has a gate report with verdict `accepted` and the run has no `gate` key, work and cruise must not stop with `failed` and `Log: none`. Stop with a block that names the report, its verdict and `the gate can not accept` (as a gate session writing `accepted` does), or refuse with the gate accepted message and `Next: blt-loop audit ID --gate (the gate repairs ...)`. No role session starts for that report.
- Where: `src/loop/session.rs:617`, `src/loop/engine/driver.rs:1575` (`start_named_role`), the gate accepted path in `src/loop/engine/driver.rs`; `tests/cli.rs`.
- Done when: a test with a review issue whose current gate report has verdict `accepted` and a profile with no `gate` key runs `blt-loop work ID` (and the cruise path): the output names the gate report and `the gate can not accept` (or the refusal with its Next), no lead/closer starts, and the issue stays `review`. The test fails on the current code with `Stop: ... failed` / `Log: none`.

### D2 (P3) Make status main agree with the other commands for accepted gate reports (lead-2)

- Change: `blt-loop status ID` must not refuse forever because an old round has an accepted gate report whose named Next repair cannot reach it. Check only the current round like `accept`, `close`, the lead, extra auditors and the engine, so an old round's accepted gate report does not block status main; a current round's accepted gate report still refuses with its repair Next.
- Where: `src/loop/status.rs:1410-1414`; `tests/cli.rs`.
- Done when: a test with an accepted gate report in round 01 after advancing to round 02 (and no accepted report in round 02) shows `blt-loop status ID` succeeds and `status ID 1` still refuses its report path; a current round accepted report still refuses with `Next: blt-loop audit ID --gate (the gate repairs ...)`. The test fails on the current code (status main refuses with an impossible old-round Next).

### D3 (P3) Start the gate from words in session mode (lead-4)

- Change: Add a documented way to start the gate in a new session, in the shape of `--extra`: `blt-loop session one ID audit --gate` and `blt-loop session start ID audit --gate`, or a `gate` role; update `loop/roles/invoke.md` and `loop/README.md` (and the role list usage) like the extra auditor form. The session must run the gate role text with the gate accepted refusal; it must refuse an open issue or a round that already has another audit report as `audit ID --gate` does.
- Where: `src/loop/session.rs:1249-1255` and `:1311` (session one/start parsing and role checks), `loop/roles/invoke.md:41-43`, `loop/README.md:270-272` and `:296-300`, `loop/SKILL.md` if the syntax changes; `tests/cli.rs`.
- Done when: a test with `invoke: "session"` and a `review` issue runs the documented gate session form, gets the gate prompt (`# Role: gate`), and the run ends with the gate report; the invalid form refuses with usage. `blt-loop session one ID gate` no longer gives `unknown role "gate"`, or the docs state that gate starts only here/in the engine and the test covers the refusal and docs.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-3 (P3) report path read-only or a directory | Existing behavior of the shared `create` helper, also used by lead and extra auditors; not introduced by B197 and not in the contract. Out of scope of this issue. |

## Decided by the person

No person reply was possible in this automated session (the question tool was cancelled). Assumption: lead-1, lead-2 and lead-4 are in scope as D1-D3; lead-3 is rejected as existing shared behavior. No contract or scope point changes; the contract is not changed.

## Sources

- `.blt/docs/11a9f1496a/review/round-01/audit-lead.md` (lead, changes needed, 4 findings). No other auditor reports in this round.
- `.blt/docs/11a9f1496a/review/round-01/handoff.md`
- lead-1: D1. lead-2: D2. lead-3: rejected. lead-4: D3.
