# Decision: B129, round 47

## Verdict

changes needed

## Changes

Stage 13a work is good on Linux and Windows: all gates pass (my runs:
fmt, Clippy, Windows Clippy, `git diff --check`, `cargo test --locked`
579, `cargo +1.89 test --locked` 579, `tests/cli.rs` with no `blt` 488);
a new record of the 8 changed cases from `v1.5.0` gives the same bytes;
coverage and product mutants are caught (`audit-lead.md`, report 2).
Stage 13a is not accepted until D1-D3 are done. This round stays in stage
13a: no stage 14 work, no push, no CI run, no install from the branch.

### D1 (P1) macOS: `session/launch-prompts` shell replay

- Change: from lead-1 and 2-1. The new case fails on macOS in the shell
  replay (`[shell] call 0 normalize[2]: rule temp anchor not found`; 1.5.0
  writes the real `/private/var/folders/...` temp path). Treat it as the
  known macOS shell difference of G4, as `session/git-failure-after-start`
  (round 45 D1): skip only the shell replay on macOS; the Rust hand-off
  runs there. The Linux recorded bytes do not change.
- Where: `tests/golden/loop/session/launch-prompts/recipe.json`.
- Done when: `cargo test --locked --test loop_golden` is green on
  billet-mac on the handoff fingerprint (the navigator's runs), and the
  Rust hand-off of `session/launch-prompts` runs and passes there; no
  other new case is red on macOS.

### D2 (P1) CI ubuntu: GNU `mkdir` text in two `-e1` goldens

- Change: from lead-2 (CI 49156963327 on stage 13 commit `b7a5f2f`,
  navigator note 2026-12-13 21:20). `session/one-e1` call 0 and
  `session/start-status-e1` call 1 hold the GNU text `mkdir: cannot create
  directory '...': File exists`; the CI runner prints `mkdir: Already
  exists`. Make these shell-only cases pass with any `mkdir` text on Linux,
  with no hand edit of a recorded `expected` (G2), and keep the 1.5.0 bytes
  of stdout and exit code checked. The `-e1-rust` cases do not change.
- Where: `tests/golden/loop/session/one-e1/`,
  `tests/golden/loop/session/start-status-e1/`, and the harness
  (`tests/loop_golden.rs`, `tests/loop_golden/*`) only if needed.
- Done when: both cases pass locally (GNU `mkdir`) and with a `mkdir` that
  prints `mkdir: Already exists` (show a local probe in the handoff); the
  other goldens and gates pass. CI on the next stage commit (navigator) is
  green on ubuntu.

### D3 (P2) `loop_receive_signal_during_take_cleans_up` shows the cause

- Change: from lead-3 and the person's question on billet-mac run 1
  (`tmp/remote/billet-mac-20261213-223318.log:567`). Judgement: a stage 12
  test fault, not a proven product fault. The test waits only for the
  `signal-ready` file and 15 s; when receive ends early, it gives `receive
  never entered wait_ci` with no output of receive (my probe: a failing
  `gh pr` call gives that message after 15.23 s). The Mac failure is
  likely a slow or faulty host (19 of 20 logged runs pass, 0.7 s locally),
  but the test cannot show it.
- Where: `tests/cli.rs:40609-40645`.
- Done when: when receive ends before `wait_ci`, the test fails at once
  with receive's exit code, stdout and stderr (show a probe in the
  handoff); it does not fail only because a fixed short time passed while
  receive still runs; it still checks exit 143, no lock, no work dir and
  one worktree. The test passes on Linux and in the navigator's macOS
  runs.

For D1-D3: the README gates (`cargo fmt --check`,
  `cargo clippy --locked --all-targets -- -D warnings`,
  `cargo test --locked`), `cargo +1.89 test --locked`, Windows Clippy, and
  `tests/cli.rs` with no `blt` on `PATH` pass.

## Rejected points

| Point | Reason |
| --- | --- |
| 2-1 at P2 | Same fault as lead-1; taken as D1 at P1: it makes `cargo test --locked` red on macOS (a broken gate). |
| Report 2, "Not verified": ubuntu CI not audited | Taken by the lead as D2. |

## Decided by the person

- Question 1 (`questions/04-lead.md`): report 2 is done; this decision uses
  it.
- The person asked to judge the Mac failure of
  `loop_receive_signal_during_take_cleans_up`: a stage 12 test fault that
  hides the cause; D3.
- No contract point changed.

## Sources

- `blt show B129` (Done when 2, 4, 5, 10, 11; Q3, QA, QB; G2, G4;
  notes 2026-12-11 05:08:03, 2026-12-13 21:20, 22:31:24).
- `review/round-47/handoff.md`; reports `review/round-47/audit-lead.md`
  and `review/round-47/audit-2.md`; `review/round-46/decision.md`.
- `tmp/remote/billet-mac-20261213-{223318,224213,230659}.log`,
  `billet-win-20261213-223318.log`; `gh run view 49156963327 --log-failed`.
- `git show v1.5.0:loop/bin/loop`.
- My runs: all gates, re-record of 8 cases, mutants, the D3 probe.
