# Decision: B129, round 07

## Verdict

changes needed

## Changes

Stage 1 is accepted with no open findings (`audit-lead.md` of this round, the only report). Round 06 D1 and D2 pass their checks. By Q3 the person commits stage 1 on branch `b129-port-blt-loop-to-rust`; round 08 starts only after that commit. Round 08 is stage 2 only.

### D1 (P2) Stage 2: Status and report

- Change: stage 2 of `architecture.md` `## Steps`: `status ID [ROUND]`, `report ID`, and the one start check function (P5) that `Next:` uses, with the 1.5.0 rule of B138 option A. First record their goldens from `v1.5.0` (G2), then port them and turn on the hand-off for them. Registry lookup with real paths: a working directory whose name ends in a line break uses its own registry (B147).
- Where: `src/loop/`, `loop/bin/loop` (hand-off lines only), `tests/golden/loop/status/**`, `tests/golden/loop/report/**`, `tests/loop_golden.rs`, and the `tests/cli.rs` harness if needed.
- Done when: the stage 2 check of `## Steps`: goldens recorded on Linux, including one per `Next:` kind, the B138 cases (optional roles left out during a supervisor run, main roles kept) and the B147 case; they pass against the shell and against Rust (hand-off); all goldens and all tests in `tests/cli.rs` pass with the hand-off on; the README gates pass; `cargo check --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden` passes. The handoff names each written case with its reason (E1 now also covers the shell's own error lines of a failed command). Nothing is installed from the branch (A10).

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 (P3): no shell "git: not found" lines when Git is found only from the subfolder | The person counts it under E1; the contract now says so. Stdout and exit code match 1.5.0 (probe in `audit-lead.md`). |
| Contract notes not done (B105/B138, B115, B147) | Planned for stages 2, 3 and 13; B147 and the `Next:` part of B105/B138 are in D1. |

## Decided by the person

- lead-1 is allowed under E1. Changed contract point: `## Change`, the golden point, now ends with "E1 also covers the error lines that the 1.5.0 shell prints for any failed command, with the script path and line number (for example `loop: 886: git: not found`), not only for system tools: blt-loop leaves these lines out; stdout and exit code stay as in 1.5.0." (`blt update B129`, note by lead.)
- Stage 1 is accepted. The verdict is `changes needed` with stage 2 now (`blt rework B129`); the person commits stage 1 before the developer starts round 08.

## Sources

- `.blt/docs/50887669ec/review/round-07/audit-lead.md`, `handoff.md`; `.blt/docs/50887669ec/review/round-06/decision.md`; `blt show B129`; `architecture.md` E1-E6, G2-G5, `## Steps` stages 1-2; gates, probes and mutants listed in the audit report.
