# Decision: B129, round 27

## Verdict

changes needed

## Changes

Stage 7 (close) stays in fix rounds (Q3). Do not start stage 8. D1-D4 of
round 26 are done (see `audit-lead.md`, "Verified claims").

### D1 (P3) The `.git` snapshot rule keeps `loop-close-*` folders and their files (lead-1)

- Change: with `skip_git_internal`, keep every `loop-close-*` entry in
  the Git folder and in `worktrees/<name>/`, also a folder, with all its
  contents, so a temp folder that blt-loop leaves (`loop-close-files.*`,
  `loop-close-report.*`) shows in the delta and fails the case. Git's
  own files stay out as now.
- Where: `tests/loop_golden/sandbox.rs` (`git_snapshot_entry`);
  `tests/loop_golden.rs` (`snapshot_skips_git_internal_but_keeps_close_state`).
- Done when: the test also makes a `loop-close-*` folder with a file in
  it (in the Git folder and in `worktrees/<name>/`) and checks that the
  delta has the folder and the file; the mutant that drops the folder
  keep fails that test; all close and dev goldens pass on the shell and
  the hand-off; any `expected.json` that changes is recorded again from
  `v1.5.0` (no hand edit, G2).

All changes: the README gates, `cargo +1.89 test --locked` and
`cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
pass. No push, no CI run, no install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| Mutant M3 for D4 not run by the lead | The tool check refused the run; code reading (`src/loop/close.rs:1128-1148`) and the recorded case support the dev's mutant result. Not a change. |
| macOS and Windows runs of the new goldens | No CI in a round (note of 2026-12-11 05:08:03); the navigator checks CI after the stage commit. |

## Decided by the person

No contract point changed. The person was not asked: the change comes
from D2 of round 26 and G1 (the files that blt-loop changes are part of
the result).

## Sources

- `blt show B129` (Change, Done when 2, 4, 10, Q3, QB, notes of
  2026-12-11 05:08:03 and 14:07:57); `architecture.md` (G1, G2, G4, G5,
  stage 7).
- `review/round-26/decision.md`; `review/round-27/handoff.md`;
  `review/round-27/audit-lead.md`, the only report of this round.
