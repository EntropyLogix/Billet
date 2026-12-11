# Decision: B129, round 22

## Verdict

changes needed

## Changes

Stage 5 (contract roles) is accepted with no open findings. The only
report used is `audit-lead.md` of this round (`blt-loop status B129`
shows no other report). Round 21 D1-D4 are done (probes give the
`v1.5.0` bytes; the four new recorded goldens fail for each of the six
mutants; all gates pass). The verdict starts stage 6 under Q3; it asks
for no more stage 5 changes. In night mode the navigator commits stage 5
on `b129-port-blt-loop-to-rust` (note of 2026-12-10 21:13:50). Do not
start stage 6 before that commit.

### D1 (P2) Stage 6: Developer and review

- Change: record the stage 6 goldens from `v1.5.0` before porting, then
  port `dev ID`, `audit ID` in review (auditor and lead auditor),
  `audit ID --extra [N]`, the `checkout` and `worktree` modes, and the
  handoff and code fingerprint checks (architecture stage 6; `v1.5.0`
  lines 1080-1320, 1433-1800), and turn on the hand-off for these forms
  only. `audit ID...` (archive auditor), `close`, `archive` and the
  other later stages stay in the shell. New error lines use the 1.5.0
  form `blt-loop: <message>` plus `Next:` where the command's other
  refusals have one.
- Where: `src/loop/` (a new module for these roles, reusing
  `contract_role.rs` and `issue.rs` where it fits), `loop/bin/loop`
  (hand-off only), `tests/golden/loop/dev/**`,
  `tests/golden/loop/audit/**` (review forms), `tests/loop_golden.rs`,
  and the harness in `tests/cli.rs` if needed.
- Done when: recorded goldens cover `dev ID`, `audit ID` in review and
  `audit ID --extra [N]` of the 1.5.0 usage, in `checkout` and
  `worktree` mode: their usage refusals, a success path for each (first
  round and later round, with the handoff, reports and decision files
  written from templates in the case files), each kind of refusal, and
  a changed, matching and missing code fingerprint. Each written case
  has its reason in the handoff. All goldens pass against the shell and
  the Rust hand-off; all CLI tests pass with the hand-off on. A mutant
  for each behavior point of the stage is caught by its tests. The
  README gates, `cargo +1.89 test --locked`, and
  `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
  pass. While night mode lasts, no push and no CI run; when the person
  ends it, a green CI run of the handoff tree on `b129-ci` (run ID and
  commit in `handoff.md`), as in the note of 2026-12-10 12:10:58. No
  install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| macOS and Windows runs of the stage 5 goldens | Not a finding: night mode has no CI run; the CI check by hand covers them. |

## Decided by the person

No contract point changed. The person was not asked: no point of
contract or scope is open. Stage 6 starts only after the commit of
stage 5 (Q3). The macOS and Windows runs of stage 5 wait for the CI
check by hand that the night mode note names.

## Sources

- `blt show B129` (Change, Done when 2-4, Q3, QA, QB, night mode note);
  `architecture.md` (G2, E1, Steps stage 6);
  `review/round-21/decision.md`; `review/round-22/handoff.md`;
  `review/round-22/audit-lead.md`.
