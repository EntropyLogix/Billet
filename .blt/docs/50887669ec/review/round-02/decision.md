# Decision: B129, round 02

## Verdict

changes needed

## Changes

Stage 0 is accepted with no open findings (`audit-lead.md` of this round, the only report). By Q3 the person commits stage 0 on branch `b129-port-blt-loop-to-rust`; round 03 starts only after that commit. Round 03 is stage 1 only.

### D1 (P2) Stage 1: Core

- Change: stage 1 of `architecture.md` `## Steps`: `[[bin]] blt-loop` in `Cargo.toml`, the basics of A1-A6, the hand-off of A8 in `loop/bin/loop` and in the `tests/cli.rs` harness. Commands: no arguments and `-h`/`--help`/`help` (usage), an unknown command, the old names of P4 (B153), `flow`, `fingerprint`, the version warning. First record their goldens from `v1.5.0` (G2), then port them.
- Where: `Cargo.toml`, new `src/loop/` (or the name the developer picks), `loop/bin/loop` (hand-off lines only), `tests/cli.rs` harness, `tests/golden/loop/**`, `tests/loop_golden.rs`.
- Done when: the stage 1 check of `## Steps`: the goldens of these commands are recorded on Linux and pass against the shell and against Rust (hand-off); the B153 case passes for Rust also where the shell run skips it; all goldens and all tests in `tests/cli.rs` pass with the hand-off on; the README gates pass; `cargo check --target x86_64-pc-windows-msvc --bin blt-loop` passes. The version warning case shows how E6 is handled when the Rust built-in version and the skill `VERSION` written by `set_up_mode` differ (see "Not verified" in `audit-lead.md`); the handoff names it. During the port nothing is installed from the branch (A10).

## Rejected points

| Point | Reason |
| --- | --- |
| Contract notes not done (B138, navigator items, B147, B153) | Planned for later stages in `## Steps`; the handoff names the stage of each. B153 is part of D1. |
| `architecture.md` `## Steps` "One stage is one review round" | The contract (Q3, changed in round 01) is first; not changed in this round. |

## Decided by the person

- Stage 0 is accepted. The verdict is `changes needed` with stage 1 now (`blt rework B129`); the person commits stage 0 before the developer starts round 03.

## Sources

- `.blt/docs/50887669ec/review/round-02/audit-lead.md`, `handoff.md`; `.blt/docs/50887669ec/review/round-01/decision.md`; `blt show B129`; `architecture.md` `## Steps`; gates, probes and mutants listed in the audit report.
