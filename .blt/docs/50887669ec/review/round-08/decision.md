# Decision: B129, round 08

## Verdict

changes needed

## Changes

The two stage 1 CI fixes are accepted with no open findings. The only
report used is `audit-lead.md` of this round. The verdict keeps stage 2
pending under Q3; it does not ask for more stage 1 changes. The person
commits the fixes on `b129-port-blt-loop-to-rust` and checks CI on that
commit. Do not start stage 2 before that commit has green CI.

### D1 (P2) Stage 2: Status and report

- Change: carry over D1 from round 07. Record the stage 2 goldens from
  `v1.5.0` before porting `status ID [ROUND]` and `report ID`. Turn on
  the hand-off for both. Use one role start check for `Next:` with the
  1.5.0 rule (B138 option A), for later use by `session start`. A
  working directory whose name ends in a line break uses its own
  registry (B147).
- Where: `src/loop/`, `loop/bin/loop` (hand-off only),
  `tests/golden/loop/status/**`, `tests/golden/loop/report/**`,
  `tests/loop_golden.rs`, and the harness in `tests/cli.rs` if needed.
- Done when: Linux recordings cover each `Next:` kind, B138 (optional
  roles left out in an active supervisor run, main roles kept), and B147.
  The stage 2 goldens pass against the shell and the Rust hand-off. All
  goldens and CLI tests pass with the hand-off on. The README gates and
  `cargo check --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden`
  pass. The handoff names each written case and why it is written. No
  install from the branch.

## Rejected points

None.

## Decided by the person

Round 08 fixes only the two stage 1 CI failures. Stage 2 waits for the
fix commit and green CI (last navigator note on B129). No contract
point changed.

## Sources

- `blt show B129` (Q3, Done when 4, last navigator note);
  `architecture.md` (P5, G2-G5, stages 1-2);
  `review/round-07/decision.md` (D1);
  `review/round-08/handoff.md` and `review/round-08/audit-lead.md`.
