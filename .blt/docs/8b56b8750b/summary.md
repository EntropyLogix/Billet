# Archive: B186

## Work

Added `peak_hours` (days and UTC time ranges) to cruise agents (`src/loop/peak.rs`, `src/loop/config.rs`, `src/loop/cruise.rs`, `src/loop/engine.rs`, `src/loop/engine/driver.rs`, `src/clock.rs`).
When a role would start in peak hours, cruise picks the next agent not in peak, or waits until the peak ends and prints one wait line per role.
Added `--allow-peak` to start in peak for one run (refused if a run is already active).
A running role keeps going into peak. Work mode ignores peak hours.
A peak wait takes no parallel place, releases the close lock and prints no close-wait line; a running session keeps its place.
After a usage limit of a replacement agent, cruise waits for an untried agent still in peak.
Due extra auditors start after peak while another auditor runs, after a fingerprint check.
After peak ends, a started issue with no free place waits and shows `waits for a free place`.
Preparation waits (designer, architect, contract-audit) show the wait and take no place.
Updated `loop/README.md`, `loop/roles/navigator.md`, `loop/roles/config.md`, snapshots and CLI tests.

## Decisions

None. No contract or scope point changed.

## Rejected points

- Round 03 and 04 report 2 (`accepted`): probes reproduced the lead findings.
- Round 06 lead-3 (full test gate failed under host load): not caused by B186; tests passed alone on a quiet host.

## Commits

8404276d8550ff28fd033c1df5d7be79546bd2d9 Let a cruise agent wait out its peak hours

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-02/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-03/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-03/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-03/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-03/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-04/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-04/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-04/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-04/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-05/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-05/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-05/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-06/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-06/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-06/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-07/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-07/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-07/conflict-fix.diff'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-07/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/8b56b8750b/review/round-07/handoff.md'
