# Decision: B186, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Print one peak wait line for each waiting role (lead-1)

- Change: when more than one role of an issue waits for peak (extra auditors), each role prints its wait line once for one wait time. The wait or start of one role does not make another role print its line again.
- Where: `src/loop/engine/driver.rs:1424-1472` (`peak_role_entry`), `src/loop/engine/driver.rs:1601` (`start_named_role`), the table row in `src/loop/cruise.rs`, and CLI tests in `tests/cli.rs`.
- Done when: a CLI test with two extra auditors in peak and a fixed clock waits for many ticks and finds exactly one wait line for each auditor in the events; a second test with the first auditor in peak and the second free finds exactly one wait line for the first, also after the second ends; the first test fails on the code of round 03.

### D2 (P2) An issue with a running session keeps its place (lead-2)

- Change: an issue takes a parallel place while one of its sessions runs, also when another of its roles waits for peak. An issue that only waits still takes no place (round-01 D1 stays).
- Where: `src/loop/engine/driver.rs:310-331`, and a CLI test in `tests/cli.rs`.
- Done when: a CLI test with `--parallel 1`, one extra auditor running and one in peak shows that the second issue does not start while the auditor runs, and starts when only the peak wait is left; the test fails on the code of round 03.

### D3 (P2) Wait for an agent in peak after a usage limit of its replacement (lead-3)

- Change: when the agent that replaced one in peak ends with a usage limit, and an entry that did not run in this round is in peak, cruise waits for that peak to end, prints the wait line, then starts that entry. `no agent left` comes only when every entry ran to a usage limit. `Agents tried` names only agents that ran. An entry that hit a usage limit does not start again in the round without an answer `again`.
- Where: `src/loop/engine/driver.rs:739-785` (`process_completed`), `src/loop/engine/driver.rs:1424-1521`, the closer step at `src/loop/engine/driver.rs:1195-1211`, and a CLI test in `tests/cli.rs`.
- Done when: a CLI test with `dev` = `claude` in peak, then `codex` free, and `CRUISE_LIMIT=dev:codex` shows the wait line for `claude` and no `no agent left`; at a clock after the peak `claude` starts and the issue closes; the test fails on the code of round 03. The present tests for `no agent left` still pass.

### D4 (P3) Name the agent that will start in the close-wait line (lead-4)

- Change: the close-wait line names the entry that the peak check found.
- Where: `src/loop/engine/driver.rs:1214-1272`, and a CLI test in `tests/cli.rs`.
- Done when: a CLI test with `closer` = `claude` in peak, then `codex` free, and two issues shows `agent codex` in the line `waits for the close of`.

The gates from the README pass after all changes, `cargo +1.89 test --locked` included.

## Rejected points

| Point | Reason |
| --- | --- |
| Verdict `accepted` of report 2 | Probes reproduce lead-1 to lead-4. The report has no findings to judge. |

## Decided by the person

No answer was collected in this session. No contract point is changed. Advice given to the person: D3 follows from the contract text "If none, it waits until the peak ends"; keep it in this issue.

## Sources

- `cd /config/workspace/Billet && blt show B186`
- `.blt/docs/8b56b8750b/review/round-03/handoff.md`
- `.blt/docs/8b56b8750b/review/round-01/decision.md`, `.blt/docs/8b56b8750b/review/round-02/decision.md`
- `.blt/docs/8b56b8750b/review/round-03/audit-lead.md` (lead, finished): lead-1: D1; lead-2: D2; lead-3: D3; lead-4: D4.
- `.blt/docs/8b56b8750b/review/round-03/audit-2.md` (auditor 2, finished): no findings.
