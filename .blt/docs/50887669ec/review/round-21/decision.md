# Decision: B129, round 21

## Verdict

changes needed

## Changes

Stage 5 (contract roles) is not yet accepted. The only report used is
`audit-lead.md` of this round (`blt-loop status B129` shows no other
report). This is a fix round of stage 5 (Q3): no stage 6 work.

For all changes: all goldens pass against the shell and the hand-off;
all CLI tests pass with the hand-off on. The README gates,
`cargo +1.89 test --locked`, and
`cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
pass. While night mode lasts, no push and no CI run. No install from
the branch.

### D1 (P2) Same root as 1.5.0 for the dispatched contract audit (lead-1)

- Change: when the shell hands contract `audit ID` to Rust, the root in
  `Root:`, `Read:` and `{{BLT}}` is the 1.5.0 `ROOT`, also when
  `BLT_DIR` names the registry through a symbolic link.
- Where: `src/loop/contract_role.rs` (dispatched path),
  `loop/bin/loop` (hand-off of `audit` only, if needed).
- Done when: the probe of lead-1 (`BLT_DIR=link/.blt`, `link -> .`)
  gives the 1.5.0 bytes through the hand-off; the golden of D2 that
  covers it passes in shell and hand-off modes and fails without the
  fix.

### D2 (P2) Goldens for the contract roles with BLT_DIR (lead-2)

- Change: record from `v1.5.0` cases of `design`, `arch` and contract
  `audit` with `BLT_DIR` set: a relative value from a subfolder, and a
  path through a symbolic link (lead-1).
- Where: `tests/golden/loop/{design,arch,audit}/**`.
- Done when: the cases are recorded, not edited, and pass in shell and
  hand-off modes; mutants M7 (dispatched `BLT_DIR` ignored), M11 (no
  `BLT_DIR=` in the `blt` lines) and M12 (no `BLT_DIR` for
  `blt claim`/`unclaim`) of `audit-lead.md` each fail them; the handoff
  names the mutants and their results.

### D3 (P3) Golden for a previous audit path that is a folder (lead-3)

- Change: record from `v1.5.0` a contract `audit` case in which
  `contract-audit-prev.md` is a folder and the report says
  `changes needed`.
- Where: `tests/golden/loop/audit/**`.
- Done when: the case passes in shell and hand-off modes and fails for
  mutant M3 (`previous.is_dir()` taken as false).

### D4 (P2) Loop name as in 1.5.0 when HOME is a symbolic link (lead-4)

- Change: the loop name (`LOOP`) of every ported command is the 1.5.0
  one when HOME is a symbolic link to the folder that holds the script:
  1.5.0 compares the real script path with `$HOME` as written
  (`v1.5.0` lines 40-46).
- Where: `src/loop/issue.rs` (`loop_name`), and a golden case.
- Done when: the probe of lead-4 gives the 1.5.0 bytes for `status B1`
  and `design B1`; a recorded golden with HOME as a link (Unix) passes
  in shell and hand-off modes and fails without the fix.

## Rejected points

| Point | Reason |
| --- | --- |
| Missing 1.5.0 lines `awk: read error`, `mkdir: ...`, `cannot create ...` | Not a finding: E1. |
| Direct Rust `audit ID --flag` and `audit` on a review issue print the usage and "unknown role" | Not a finding: these forms are stage 6; on Unix the shell runs them, as `tests/loop_golden.rs:1049` shows. |
| Mutant M5b (dispatched loop name from `loop_name`) lives | Not its own finding: it differs only in the case of lead-4 (D4). |
| Mutant M10 (`audit ID --flag` in direct mode) | Not made: stage 6 form. |
| macOS and Windows runs of the stage 5 goldens | Not a finding: night mode has no CI run; the CI check by hand covers them. |

## Decided by the person

No contract point changed. The person was not asked: no point of
contract or scope is open. D4 fixes a stage 2 regression in this stage 5
fix round; it is a fix of the port ("its output does not change"), not
a new stage.

## Sources

- `blt show B129` (Change, Done when 2-4, Q3, QA, QB, night mode note);
  `architecture.md` (G2, G4, E1, Steps stage 5);
  `review/round-20/decision.md`; `review/round-21/handoff.md`;
  `review/round-21/audit-lead.md`; `v1.5.0` `loop/bin/loop` lines 20-46,
  372-440, 741-800, 1395-1433, 4095-4122, 11310-11330.
