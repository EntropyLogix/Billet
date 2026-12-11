# Decision: B129, round 29

## Verdict

changes needed

## Changes

Stage 8 gets a fix round (Q3) with D1-D4. Do not start stage 9.

### D1 (P1) Close goldens pass on CI (lead-1)

- Change: the close goldens do not depend on the Git version, and pass on
  Windows. `expected.json` stays recorded from `v1.5.0`, not edited by
  hand. A failed normalize rule also prints the exit code, stdout and
  stderr of the call.
- Where: `tests/golden/loop/close/{branch-gates,conflict,forms}`,
  `tests/loop_golden/`, and `src/loop/close*` if the Windows cause is
  there.
- Done when: the three cases do not compare the Git text named in lead-1
  and still compare every line of blt-loop; a harness test shows the
  output in the normalize error; the handoff names the Windows cause with
  the code line, or says that the next CI log must show it. The next CI
  run of the navigator is the proof.

### D2 (P2) Refuse a summary with no line break at its end (lead-2)

- Change: `archive --finish` and `close` give the 1.5.0 result.
- Where: `src/loop/archive.rs` (`archive_shown`),
  `tests/golden/loop/archive/`.
- Done when: goldens recorded from `v1.5.0` cover both commands and pass
  on the shell and the hand-off. If the macOS shell gives another result,
  the case is in the listed set of G4.

### D3 (P2) Tests for eight behavior points (lead-3)

- Change: add golden or CLI tests for A14, A15, A17, A21, A24, A27, A36
  and A38.
- Where: `tests/golden/loop/archive/`, `tests/cli.rs`.
- Done when: each of the eight mutants makes an archive test fail; the
  handoff lists mutant and test.

### D4 (P3) Show Git's error lines as 1.5.0 does (lead-4)

- Change: stderr of the Git calls in lead-4 is the same as in 1.5.0, also
  in `status`; `close` prints `blt-loop: archive commit failed` when
  `git rev-parse --git-common-dir` fails.
- Where: `src/loop/status.rs`, `src/loop/archive.rs`.
- Done when: a test with a missing tree object compares stderr of the
  shell and the hand-off for `archive`, `close` and `status`.

For all: the README gates, `cargo +1.89 test --locked` and Windows Clippy
pass. No push, no CI run and no install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| `archive` refuses in a folder whose name ends in a line break | 1.5.0 refuses for any path with a line break in it; no new behavior. |
| Double `blt: warning:` line in `close ID` with the hand-off | Only the script and the binary together do it; stage 14 removes the script. |
| Missing text of `mktemp`, `mv`, `awk` | Allowed by E1. |
| Mutants A4, A16, A19, A20, A29, A31 | The probe shows no changed result: another check refuses first. |

## Decided by the person

Answer in `questions/01-lead.md` (navigator for the person):

- Contract changed: Done when 7. Each installed skill folder also has
  `templates/summary.md` (`blt-loop archive` prints its path), and release
  archives carry `loop/templates/summary.md`. The output stays as in
  1.5.0. The same change is approved for A2 of `architecture.md`, which
  the lead does not write; where A2 says that the skill folder needs no
  `templates/`, Done when 7 is the rule.
- Stage 14 does this work. It also adds a test: every skill file path that
  blt-loop output names exists in the installed skill folder.
- Nothing of this is work for round 30.

## Sources

- `blt show B129`; `questions/01-lead.md`; `architecture.md` (A2, A6, G2-G5, E1-E6, stage 8);
  `review/round-28/decision.md`; `review/round-29/handoff.md`;
  `review/round-29/audit-lead.md`, the only report of this round.
