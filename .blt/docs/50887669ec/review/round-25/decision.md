# Decision: B129, round 25

## Verdict

changes needed

## Changes

Stage 6 (developer and review) is accepted with no open findings. D1 of
round 24 is done. The verdict starts stage 7 under Q3; it asks for no more
stage 6 changes. The navigator commits stage 6 on
`b129-port-blt-loop-to-rust` (notes of 2026-12-11 05:04:56 and 05:08:03).
Do not start stage 7 before that commit. If the CI run of that commit is
red on an OS, its fix is part of the next round.

### D1 (P2) Stage 7: Close

- Change: record the stage 7 goldens from `v1.5.0` before porting, then
  port `close ID` and its internal forms `--finish [--summary TEXT]`,
  `--rebase`, `--approve-conflict KEY`, `--finish-conflict
  [--summary TEXT]`, `--check-base` and `--gates-passed CHECK`
  (architecture stage 7; `v1.5.0` lines 1800-3170, and the helpers before
  them that they use). Turn on the hand-off for these forms only. `close`
  of closed issues with an uncommitted `summary.md` (one or more IDs),
  `archive` and the later stages stay in the shell. No new behavior: ideas
  for `close` in other issues are not part of this port.
- Where: `src/loop/` (a new module for close, reusing `issue.rs`,
  `status.rs`, `fingerprint.rs` and `review_role.rs` where it fits),
  `loop/bin/loop` (hand-off only), `tests/golden/loop/close/**`,
  `tests/loop_golden.rs`, and `tests/cli.rs` if needed (G7).
- Done when:
  - Recorded goldens cover each form above: its usage refusals, a success
    path, and each kind of refusal. They cover the branch closer and the
    main closer, a start at a later step, gates `still valid` and
    `run again`, and one full conflict path (`--rebase`,
    `--approve-conflict`, `--check-base`, `--gates-passed`,
    `--finish-conflict`). They check the files and the commits that are
    left. Each written case has its reason in the handoff.
  - Golden or CLI tests show the result when `git` or `blt` fails in the
    middle of `--finish`, `--rebase` and `--finish-conflict`, and when the
    same command then runs again: as in 1.5.0.
  - All goldens pass against the shell and the hand-off; all CLI tests
    pass with the hand-off on. Each behavior point of the stage has a
    mutant that its tests catch.
  - The README gates, `cargo +1.89 test --locked`, and
    `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
    pass. No push, no CI run and no install from the branch (note of
    2026-12-11 05:08:03).

## Rejected points

| Point | Reason |
| --- | --- |
| A Git top folder whose name ends in a line break gives another `now:` line than 1.5.0 | Allowed by E4: blt-loop uses the real folder. |
| macOS and Windows runs | Not a finding: by the note of 2026-12-11 05:08:03 the lead checks no CI. |

## Decided by the person

No contract point changed. The person was not asked: no point of contract
or scope is open. Stage 7 starts only after the commit of stage 6 (Q3).

## Sources

- `blt show B129` (Change, Done when 2-4, Q3, QA, QB, notes of
  2026-12-11); `architecture.md` (G2-G7, E1-E6, stages 6 and 7).
- `review/round-24/decision.md`; `review/round-25/handoff.md`;
  `review/round-25/audit-lead.md`, the only report of this round.
