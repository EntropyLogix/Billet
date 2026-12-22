# Decision: B267, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Read a relative `shared` path of another project from that project's root

- Change: in `other_shared_notes`, when the `shared` text of another project is a relative path (not `~`, `~/...` or absolute), join it to that project's root (its key in `navigator`) before it is normalized, deduplicated and shown. Absolute and `~` paths stay as now. From finding lead-1 (case group: `../x`, `x/y`, `.`).
- Where: `src/loop/config.rs:732` (`LoopFile::other_shared_notes`), `src/loop/config.rs:1366` (`normalize_shared_dir`); test in `tests/cli.rs` (`loop_navigator_shared_not_set_header_line`).
- Done when: with loop file `{"navigator":{"P/elsewhere/app":{"shared":"../team"}}}`, `blt-loop navigate` and `blt-loop navigate load` name `P/elsewhere/team` (with `~` when under HOME) as DIR, not `../team`; the same directory given once as relative and once as absolute by two projects is named one time; a test asserts both; the README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Mutant m9 (own project key not skipped) survived | Equivalent mutant: the line shows only when the own entry has no string `shared`, so the own key never adds a directory. No test needed. |
| `~/Team` and `~/team` named two times | Not reproduced as a fault: on this file system they are two directories. On a file system that ignores letter case the effect is small (two names for one directory). Under "Not verified" in `audit-lead.md`. |
| Windows branch of `normalize_shared_dir` | Not run here; the handoff's Windows clippy run covers the build. No fault found. |

## Decided by the person

No contract point changed. No question to the person: the finding needs no contract change, and there were no other reports.

## Sources

- `.blt/docs/27c4fc35d1/review/round-01/handoff.md`
- `.blt/docs/27c4fc35d1/review/round-01/audit-lead.md` (the only report; `blt-loop status B267` showed no other auditor)
