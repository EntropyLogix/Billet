# Decision: B129, round 20

## Verdict

changes needed

## Changes

Stage 4 (loop file, `config`, `invoke`) is accepted with no open
findings. The only report used is `audit-lead.md` of this round
(`blt-loop status B129` shows no other report). Round 19 D1 is done
(golden `navigate/unix-unset-home`; mutants M1-M3 caught; probes give the
1.5.0 bytes; all gates pass). The verdict starts stage 5 under Q3; it
asks for no more stage 4 changes. In night mode the navigator commits
stage 4 on `b129-port-blt-loop-to-rust` (note of 2026-12-10 21:13:50).
Do not start stage 5 before that commit.

### D1 (P2) Stage 5: Contract roles

- Change: record the stage 5 goldens from `v1.5.0` before porting, then
  port `design ID`, `arch ID` and `audit ID` on open issues (contract
  auditor): claims, documents from templates, notes and the contract gate
  (architecture stage 5; `v1.5.0` lines 600-800, 943-1044, 1395-1433,
  4095-4252), and turn on the hand-off for these forms only. `audit ID`
  in review and `dev ID` stay in the shell (stage 6). The old names
  `designer` and `architect` refuse as in 1.5.0. New error lines use the
  1.5.0 form `blt-loop: <message>` plus `Next:` where the command's other
  refusals have one.
- Where: `src/loop/` (a new module for the contract roles),
  `loop/bin/loop` (hand-off only), `tests/golden/loop/design/**`,
  `tests/golden/loop/arch/**`, `tests/golden/loop/audit/**` (open issues),
  `tests/loop_golden.rs`, and the harness in `tests/cli.rs` if needed.
- Done when: recorded goldens cover `design`, `arch` and `audit` on an
  open issue of the 1.5.0 usage, their usage refusals, a success path
  for each, and each kind of refusal, among them proposals, deferred,
  in-review and closed issues; the documents written from templates and
  the notes are in the case files. Each written case has its reason in
  the handoff. All goldens pass against the shell and the Rust hand-off;
  all CLI tests pass with the hand-off on. A mutant for each behavior
  point of the stage is caught by its tests. The README gates,
  `cargo +1.89 test --locked`, and
  `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
  pass. While night mode lasts, no push and no CI run; when the person
  ends it, a green CI run of the handoff tree on `b129-ci` (run ID and
  commit in `handoff.md`), as in the note of 2026-12-10 12:10:58. No
  install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| `place DIR` with no loop file path leaves no notes in DIR (1.5.0 leaves `index.md`, `open.md`, `topics/`) | Not a finding: E3 (navigator writes are all or nothing); the handoff names it. |
| Missing 1.5.0 lines `HOME: parameter not set`, `mv: …`, `mkdir: …` | Not a finding: E1. |
| macOS and Windows runs of the stage 4 goldens | Not a finding: night mode has no CI run; the CI check by hand covers them. |

## Decided by the person

No contract point changed. The person was not asked: no point of
contract or scope is open. Stage 5 starts only after the commit of
stage 4 (Q3). The macOS and Windows runs of stage 4 wait for the CI
check by hand that the night mode note names.

## Sources

- `blt show B129` (Change, Done when 2-4, Q3, QA, QB, night mode note);
  `architecture.md` (E1, E3, Steps stage 5);
  `review/round-19/decision.md`; `review/round-20/handoff.md`;
  `review/round-20/audit-lead.md`.
