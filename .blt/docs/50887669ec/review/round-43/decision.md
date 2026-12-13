# Decision: B129, round 43

## Verdict

changes needed

## Changes

Stage 12 (`receive N` and `--no-audit`) is accepted with no open findings.
Round 42 D1 is done: the timeout call is the only call of
`receive/ci-gates-timeout`, so no call with a short wall-clock limit
shares `gh` replies with a later call; both cases record again from
`v1.5.0` with the same bytes; they pass on Linux with a slow `date`
(0.6 s, 1.2 s); all gates pass; Windows is green
(`tmp/remote/billet-win-20261213-113903.log`); the goldens on
`billet-mac` are green 3 of 3 on this fingerprint
(`tmp/remote/billet-mac-20261213-113904.log`, `-121729.log`,
`-122938.log`; note `2026-12-13 11:42:05`). Proof: `audit-lead.md`,
"Verified claims", and report 2.

The verdict starts stage 13 under Q3; it asks for no more stage 12
changes. First the stage 12 work is committed on
`b129-port-blt-loop-to-rust`. Do not start stage 13 before that commit.
No push, no CI run and no install from the branch.

### D1 (P2) Stage 13: Work and sessions

- Change: record the stage 13 goldens from `v1.5.0` before porting, then
  port `work ID [--profile NAME] [--rounds N]`, `session
  start|one|wait|answer|stop|probe` and the internal `_run` and
  `_commit` (architecture stage 13; `v1.5.0` lines 7464-8510:
  `new_run`, `launch`, `detach`, `session_run`, `record_session`,
  `repeat_allowed`, `role_checks`, `prepare_dev`, `session_start`,
  `session_one`, `session_launch`, `session_report`, `session_wait`,
  `session_answer`, `session_stop`, `session_probe`, `session_commit`,
  `role_session`, `contract_audit_is_next`, `work_limit_stop`,
  `role_work`, `record_supervisor`, `preparation_note`; reuse what
  earlier stages ported). `session start` and `status` (`Next:`) use the
  one start check of stage 2 (P5, B138 option A). Process groups on Unix
  and Windows run in Rust (E5). Turn on the hand-off in `loop/bin/loop`
  for `work` and `session`; the later stages stay as they are. These
  commands run only `git`, `blt` and the agent programs from `PATH` (no
  `jq`, `awk`, `sed`, `setsid`, `perl`, `date`, `sh`). No new behavior.
- Where: `src/loop/` (a work and session module, the start check of
  stage 2), `loop/bin/loop` (hand-off for `work` and `session`),
  `tests/golden/loop/work/**`, `tests/golden/loop/session/**`,
  `tests/loop_golden.rs`, and `tests/cli.rs` if needed (G7).
- Done when:
  - Recorded goldens from `v1.5.0` with stubbed agents (G6) cover: usage
    refusals of `work` and of each `session` form; a success path and
    each kind of refusal per form; `--profile` and `--rounds` and their
    refusals; a session that ends, fails, asks a question (`answer`), is
    stopped, and is gone (not started again); `_run` and `_commit`. Each
    written case, and each refusal with no case, has its reason in the
    handoff.
  - One table test shows the 1.5.0 rule of P5 for each registry shape:
    during an active supervisor run `Next:` leaves out an optional role
    (designer, architect, contract audit on an open issue, extra
    auditors in review) exactly when `session start` refuses it, and
    keeps the main roles; outside a run `Next:` is as in 1.5.0. Its
    cases are goldens recorded from `v1.5.0` (Done when 3, first item).
  - Golden or CLI tests show the result when `git`, `blt` or an agent
    fails in the middle, when a session is stopped by a signal, and when
    a run record is missing, empty or not made by the tool: as in 1.5.0.
    Tests of process groups do not depend on timing (the macOS fault of
    `loop_session_does_not_start_a_gone_role_again`, B160, is not made
    worse; a new test must pass when run alone 20 times).
  - No path that these commands give to Git, `blt`, agents or print is in
    Windows verbatim form (use `src/loop/paths.rs`).
  - All goldens pass against the shell and the hand-off; all CLI tests
    pass with the hand-off on (any test that shimmed a system tool Rust
    no longer runs follows G7 and is listed in the handoff). Each
    behavior point of the stage has a mutant that its tests catch; the
    handoff lists mutant and test.
  - The README gates (`cargo fmt --check`,
    `cargo clippy --locked --all-targets -- -D warnings`,
    `cargo test --locked`), `cargo +1.89 test --locked`, Windows Clippy
    (`cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`),
    and `tests/cli.rs` with no `blt` on `PATH` pass. No push, no CI run
    and no install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| Report 2, 2-1 (P2): the three green `billet-mac` runs are not done | Taken as a point, now done with no change of code: the person chose to run the goldens two more times on `billet-mac` on this fingerprint; both are green (28 passed), so the goldens are green 3 of 3 there. The red cli test of runs 2 and 3 (`loop_closer_conflict_handles_two_stops_in_one_rebase`) is not B129 work: its body and fixture equal the merge base, and it fails the same way on `main` (B160 and its note `2026-12-13 08:02:28`). |

## Decided by the person

- Answer in `questions/02-lead.md`: wait for report 2 (done); for the
  macOS check of D1, option b: two more golden runs on `billet-mac`
  (both green), then accept stage 12.
- No contract point changed.

## Sources

- `blt show B129` (Change, Done when 2, 3, 4, 5, 10, Q3, QA, QB; notes
  `2026-12-09 19:24:38`, `2026-12-13 11:04:35`, `11:42:05`); `blt show
  B160`; `architecture.md` (G2, G4-G7, E5, P5, `## Steps` stages 12-13).
- `review/round-42/decision.md`; `review/round-43/handoff.md`; reports
  `review/round-43/audit-2.md` and `review/round-43/audit-lead.md`;
  `questions/02-lead.md`.
- `tmp/remote/billet-mac-20261213-113904.log`, `-115541.log`,
  `-120001.log`, `-121729.log`, `-122938.log`;
  `tmp/remote/billet-win-20261213-113903.log`;
  `tmp/remote/r41-mac-main2.out`.
- `git show v1.5.0:loop/bin/loop`, lines 4510-4565, 6768-6995,
  7415-7450, 7464-8510.
- My runs: gates, `cargo +1.89 test --locked`, Windows Clippy,
  `tests/cli.rs` with no `blt` on `PATH`; re-record and slow-`date`
  probes and two mutants in a temp clone.
