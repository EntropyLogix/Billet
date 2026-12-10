# Decision: B129, round 12

## Verdict

changes needed

## Changes

Stage 2 (`status`, `report`) is accepted with no open findings. The only
report used is `audit-lead.md` of this round. D1-D3 of round 11 are done
(recorded goldens; mutants MA-MD caught; CI run 48569232032 of the
handoff tree is green on Linux, macOS and Windows). The verdict starts
stage 3 under Q3; it asks for no more stage 2 changes. The person
commits stage 2 on `b129-port-blt-loop-to-rust`. Do not start stage 3
before that commit.

### D1 (P2) Stage 3: Navigator

- Change: record the stage 3 goldens from `v1.5.0` before porting
  `navigate` and all its subcommands, then turn on the hand-off for
  `navigate`. Port the navigator items of Done when 3 (E3): each
  navigator command writes all its files in one step (all or nothing),
  also `decide`, `open` and `done` when the read after the write fails;
  a failed step of the thread count refuses and changes nothing (no
  second `T1`); `move` and `topic` leave no `*.bak.*`, `move.log.*` or
  `*.append.*` files, and a failed name check reports the real error,
  not a bad name; `topic` removes the topic file when the index write
  fails after it. New error lines use the 1.5.0 form `blt-loop:
  <message>` plus `Next:` where the command's other refusals have one.
- Where: `src/loop/`, `loop/bin/loop` (hand-off only),
  `tests/golden/loop/navigate/**`, `tests/loop_golden.rs`, and the
  harness in `tests/cli.rs` if needed.
- Done when: recorded goldens cover every `navigate` subcommand of the
  1.5.0 usage, its usage refusals, a success path and each kind of
  refusal; written cases cover each E3 item and the `topic` index-write
  case, each with its reason in the handoff. All goldens pass against
  the shell and the Rust hand-off; all CLI tests pass with the hand-off
  on. The README gates, `cargo +1.89 test --locked`, and
  `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
  pass. A CI run of the handoff tree on `b129-ci`, named in `handoff.md`
  (run ID and commit), is green on Linux, macOS and Windows. No install
  from the branch.

## Rejected points

None.

## Decided by the person

No contract point changed. Stage 3 starts only after the person's
commit of stage 2 (Q3).

## Sources

- `blt show B129` (Done when 2-4, Q3, QA, QB, navigator notes);
  `architecture.md` (P5, E3, stages 2-3);
  `review/round-11/decision.md`; `review/round-12/handoff.md`;
  `review/round-12/audit-lead.md`; CI run 48569232032.
