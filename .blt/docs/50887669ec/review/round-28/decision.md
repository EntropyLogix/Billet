# Decision: B129, round 28

## Verdict

changes needed

## Changes

Stage 7 (close) is accepted with no open findings. D1 of round 27 is
done (see `audit-lead.md`, "Verified claims"). The verdict starts stage 8
under Q3; it asks for no more stage 7 changes. The navigator commits
stage 7 on `b129-port-blt-loop-to-rust` and then pushes it to `b129-ci`
and starts CI (notes of 2026-12-11 05:04:56 and 05:08:03). Do not start
stage 8 before that commit. If the CI run of that commit is red on an
OS, its fix is part of the next round.

### D1 (P2) Stage 8: Archive

- Change: record the stage 8 goldens from `v1.5.0` before porting, then
  port `archive ID...`, `archive --finish ID...`, `audit ID...` (archive
  auditor) and `close ID...` (closer of uncommitted issue archives, one or
  more IDs) (architecture stage 8; `v1.5.0` lines 3170-4004, and the
  helpers before them that they use, for example the `archive_state` use
  in `close` at lines 2002, 2109-2125 and 2903-2907). Turn on the
  hand-off for these forms only. `sync`, `contribute`, `receive`, `work`,
  `session` and the later stages stay in the shell. No new behavior:
  ideas for archive in other issues are not part of this port.
- Where: `src/loop/` (a new module for archive, reusing `issue.rs`,
  `status.rs`, `fingerprint.rs`, `review_role.rs` and `close*` where it
  fits), `loop/bin/loop` (hand-off only), `tests/golden/loop/archive/**`
  (and `close/` or `audit/` cases for the multi-ID forms),
  `tests/loop_golden.rs`, and `tests/cli.rs` if needed (G7).
- Done when:
  - Recorded goldens cover each form above: its usage refusals, a success
    path, and each kind of refusal (for example: issue not closed, no
    docs, archive already committed, unsafe paths such as a symlink in
    `.blt` or the docs folder, one bad ID among several). They check the
    files and the commits that are left (`summary.md`, removed documents,
    notes). Each written case has its reason in the handoff.
  - Golden or CLI tests show the result when `git` or `blt` fails in the
    middle of `archive --finish` and of `close ID...`, and when the same
    command then runs again: as in 1.5.0.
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
| macOS and Windows runs of the close goldens | Not a finding: by the note of 2026-12-11 05:08:03 the lead checks no CI; the navigator runs it after the stage commit. |

## Decided by the person

No contract point changed. The person was not asked: no point of contract
or scope is open. Stage 8 starts only after the commit of stage 7 (Q3).

## Sources

- `blt show B129` (Change, Done when 2, 4, 10, Q3, QA, QB, notes of
  2026-12-11 05:04:56, 05:08:03 and 14:07:57); `architecture.md` (G1,
  G2, G5, G7, `## Steps` stages 7 and 8).
- `review/round-27/decision.md`; `review/round-28/handoff.md`;
  `review/round-28/audit-lead.md`, the only report of this round.
