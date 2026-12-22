# Decision: B267, round 02

## Verdict

accepted

## Changes

none

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 (P3) hand-written absolute `shared` path with `..` not collapsed | D1 said absolute and `~` paths stay as they are. `blt-loop navigate shared` writes only clean absolute paths (probe), so only a hand-written loop file has this; both names lead to the same directory. Same kind of small effect as `~/Team` and `~/team` in round 01. No change. |
| Windows runtime of `normalize_shared_dir` and `collapse_path` | Not run here; Windows clippy passed (run by me). No fault found. |

Previous decision D1: done. Proof: `src/loop/config.rs:753` and `:1366`; tests `tests/cli.rs:79488`, `:79507`, `:79532` and `src/loop/config.rs:2183`; probe of the round 01 bug (the named DIR is now the other project's directory); mutants mA to mD killed (see `audit-lead.md`).

## Decided by the person

No contract point changed. No question to the person: no change is needed, and there were no other reports.

## Sources

- `.blt/docs/27c4fc35d1/review/round-02/handoff.md`
- `.blt/docs/27c4fc35d1/review/round-02/audit-lead.md` (the only report; `blt-loop status B267` showed no other auditor)
- `.blt/docs/27c4fc35d1/review/round-01/decision.md`
