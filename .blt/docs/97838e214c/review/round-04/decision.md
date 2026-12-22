# Decision: B247, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Avoid the first-time `navigate shared DIR` lock hang

- Change: In `src/loop/navigate.rs:1680-1708` (`Nav::shared`) and `src/loop/navigate/batch.rs:375-409,433-487`, make `navigate shared DIR` complete when the loop-file directory does not exist yet and the missing shared directory selects the same nearest existing ancestor. Do not hold one exclusive lock and then take a second exclusive lock on the same directory in the same process: reuse the held lock when both scopes select the same directory (as `Scope::place_notes` does at `batch.rs:379-405`), or acquire the locks in an order that avoids taking the same directory twice. Keep the loop-file lock through shared setup and the setting write. Add a CLI test with a fresh `HOME` that has no `.config` (and `XDG_CONFIG_HOME` unset or missing) and a project outside `HOME`, running `blt-loop navigate shared ~/new-shared`; assert exit 0, the managed files exist, and the loop file records the path. Also test two concurrent first-time `navigate shared DIR` commands for two projects with a fresh config path; assert both exit 0 and both project roots are in the loop file.
- Where: `src/loop/navigate.rs:1680-1708`; `src/loop/navigate/batch.rs:375-409,433-487`; `tests/cli.rs`
- Done when: With a fresh `HOME` (no `.config`) and missing shared directory under `HOME`, `blt-loop navigate shared ~/new-shared` exits 0 and creates the managed notes and loop-file entry instead of hanging (currently `timeout 3` exits 124). Two concurrent first-time setups both complete and the loop file holds both entries. The new CLI test passes and fails if the same-directory lock reuse is removed (for example, the probe command hangs again).

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

None.

## Sources

- Contract: `cd /config/workspace/Billet && blt show B247` (hash `278463660520503b`).
- Architecture: `.blt/docs/97838e214c/architecture.md`.
- Contract audit: `.blt/docs/97838e214c/contract-audit.md`.
- Handoff: `.blt/docs/97838e214c/review/round-04/handoff.md`.
- Gate audit: `.blt/docs/97838e214c/review/round-04/audit-gate.md`.
