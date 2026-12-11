# Decision: B129, round 19

## Verdict

changes needed

## Changes

Stage 4 is not yet accepted. The only report used is `audit-lead.md` of
this round (no other auditor reports; `blt-loop status B129` has none in
progress). Round 18 D1-D3 are done. lead-1 is accepted. This is a fix
round of stage 4 (Q3): no stage 5 work in it.

### D1 (P2) Navigator with HOME unset gives the 1.5.0 output

- Change: address lead-1. With `HOME` unset, the navigator shows paths
  as 1.5.0 does: empty where 1.5.0 prints an empty path (`Notes:
  (default) does not exist`, `Notes: made `, `the notes directory  does
  not exist.`), never `~/...` from an empty home. `place DIR` with no
  loop file path gives the 1.5.0 stderr after E1
  (`blt-loop: the file  was not made by blt-loop.` and its `Next:` line
  for `place /`). Where 1.5.0 fails in a system tool (`place notes`: `mv`
  into an empty path), a real error in the 1.5.0 form is allowed (E3).
  Same exit codes and files as 1.5.0. `HOME` set to an empty value stays
  as it is now (same as 1.5.0).
- Where: `src/loop/navigate.rs:218` (`home()`), `:549` (`show`),
  `:1120` (`place`); goldens in `tests/golden/loop/navigate/**`.
- Done when: goldens with `HOME` and `XDG_CONFIG_HOME` unset cover
  `navigate`, `navigate make`, one notes command (for example `topic`)
  and `place` with `/` and with a new folder. As 1.5.0 prints shell error
  lines here, they may be `written` cases (G3) with their reason in the
  handoff; their stdout, exit code and files are the 1.5.0 result. They
  pass against the hand-off; a mutant that treats an unset `HOME` as an
  empty one in `home()` fails them.

For all changes: README gates, `cargo +1.89 test --locked` and
`cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop
--test loop_golden -- -D warnings` pass; all goldens and all CLI tests
pass with the hand-off on. While night mode lasts, no push and no CI
run. No install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| Mutant MI (navigator uses the project folder with no loop path) | Not a finding: probes show no change in output or files; D1 adds the goldens for this case. |
| Off-by-one probe `0xdffe` in the pair check | Not a likely mistake; the range is the Unicode constant used at `src/loop/json.rs:59`. |
| macOS and Windows runs of the stage 4 goldens | Not a finding: night mode (note of 2026-12-10 21:13:50) has no CI run; the CI check by hand covers them. |
| Other `jq` versions for round 18 D1 | Not reproduced; the recorder uses `jq` of the Linux recording machine (G2). |

## Decided by the person

No contract point changed. The person was not asked: D1 keeps the 1.5.0
bytes the contract asks for (E1, E3). D1 is in stage 3 code; it is
fixed in this stage 4 round because this round changed the same
navigator code for an unset `HOME` and the fix is small.

## Sources

- `blt show B129` (Change, Done when 2-4, Q3, QA, QB, night mode note);
  `architecture.md` (G2-G5, G7, E1-E6); `review/round-18/decision.md`;
  `review/round-19/handoff.md`; `review/round-19/audit-lead.md`.
