# Decision: B129, round 37

## Verdict

changes needed

Stage 11 (`receive N --audit-only`) is not accepted yet. This is a fix
round of stage 11 (Q3): fix D1-D7 only; do not start stage 12. No push,
no CI run and no install from the branch.

## Changes

### D1 (P1) Windows receive-audit goldens pass

- Change: make the six receive-audit cases of lead-1 pass on Windows with
  no change of 1.5.0 behavior: (a) the delta of the temporary worktree
  must not depend on the host's Git system config (Git for Windows
  `core.autocrlf=true`; receive drops `GIT_*` as 1.5.0, so the case setup
  must fix the line-ending config of its repositories, or the files that
  depend on it must not be in the delta); (b) find why
  `work/owner/.git/refs/remotes/origin/main` is not in the Windows delta
  of `candidate-rebase-renumber` call 0 and make the case independent of
  it. A recorded `expected` is never edited by hand (G2); re-record from
  `v1.5.0` after a recipe change.
- Where: `tests/golden/loop/receive-audit/{accepted-and-cache,changes-and-auditor-errors,dirty-main-other-issue,no-jq,workflow,candidate-rebase-renumber}`,
  `tests/loop_golden*.rs` if needed.
- Done when: `cargo test --locked --test loop_golden` passes on Windows
  (the navigator's remote run on the new fingerprint), and on Linux in
  shell and hand-off mode.

### D2 (P1) Case-folding calls run only on case-keeping file systems

- Change: put `contract-checks` call 12 (`.blt` and `.BLT`) and
  `unix-blt-tree` call 1 (paths under `.blt` that differ only in case) in
  a case that runs only on Linux, with a name that says so; the other
  calls keep running on all their systems. No product change.
- Where: `tests/golden/loop/receive-audit/contract-checks/`,
  `tests/golden/loop/receive-audit/unix-blt-tree/`, a new Linux-only case.
- Done when: the goldens pass on macOS (shell and hand-off) and on
  Windows (Rust); the two refusals are still recorded from `v1.5.0` and
  pass on Linux.

### D3 (P1) macOS CI test of a gone role session

- Change: `loop_session_does_not_start_a_gone_role_again` must not fail
  when the process group has already ended before `kill -KILL -- -PGID`
  (CI run 48983916263, `kill: -63984: No such process`). It still shows
  `01-dev: ended, the process is gone without an exit code` and the
  refusal of the next `session start`.
- Where: `tests/cli.rs:13197-13216`.
- Done when: the test passes on Linux and on the navigator's remote macOS
  run; the handoff says how the timing fault is gone.

### D4 (P2) Test of the clean agent environment

- Change: add a test that fails when an audit agent gets a variable that
  is not in the 1.5.0 list (`RECEIVE_AGENT_ENV_NAMES`), or a `PATH` other
  than the filtered one.
- Where: `tests/cli.rs` or a golden with a stub agent that reports its
  environment; `src/loop/receive/audit.rs:781-789` stays as it is.
- Done when: mutant L9 (drop `.env_clear()` in `run_agent`) fails the new
  test.

### D5 (P2) Test of the PATH filter

- Change: add a test where `PATH` has a relative entry that holds a
  `git` (or `gh`, `blt`, agent) and receive does not run it, as 1.5.0.
- Where: golden recorded from `v1.5.0` if the harness can give a relative
  `PATH` entry, else `tests/cli.rs`.
- Done when: mutant L8 (`if dir.is_absolute()` to `if true` in
  `filter_path`, `src/loop/receive.rs:519`) fails the new test.

### D6 (P2) Test of the cached decision patch rule

- Change: add cases for a stored `accepted.json` with the same origin and
  contract but another base and candidate: (a) another patch: receive
  audits again; (b) the same patch: receive uses the record.
- Where: receive-audit goldens recorded from `v1.5.0` (or `tests/cli.rs`
  if a golden cannot make the state).
- Done when: mutant L11 (skip the `patch` check when base or candidate
  differ, `src/loop/receive/audit.rs:405-410`) fails a new test.

### D7 (P2) Tests of git and blt time-outs

- Change: add one case where `git` and one where `blt` does not answer in
  time in the middle of `receive --audit-only`, with the 1.5.0 output
  (`git did not answer in time.` / `blt ...`) and cleanup of the worktree
  and lock.
- Where: receive-audit goldens with a failing `git` or `blt` stub (G6), or
  `tests/cli.rs`.
- Done when: mutant L12 (`timed_out` prints another name for tools other
  than `gh`, `src/loop/receive.rs:323-326`) fails a new test.

For all changes: the README gates, `cargo +1.89 test --locked`, Windows
Clippy and `tests/cli.rs` with no `blt` on `PATH` pass; the handoff lists
each new case, written case reason, and the mutant each new test catches.

## Rejected points

| Point | Reason |
| --- | --- |
| Mutant L5 ("ci.yml workflow changed during the run" never given) lives | Not reachable in `--audit-only`: 1.5.0 calls `receive_workflow_id` once in this mode (line 7358); the other calls are take and CI wait (stage 12). |
| Agent "not found" text: Rust prints `<agent> not found`, 1.5.0 prints the `env` error | Error text of a failed system tool (`env`), allowed by E1. |

## Decided by the person

None in this round. No contract point changed, and no point of contract
or scope is open.

## Sources

- `blt show B129` (Done when 4, 5, 6; Q3, QA, QB; notes of
  2026-12-11 05:08:03, 2026-12-12 15:41:45, 20:41:16); `architecture.md`
  (G2, G4, G5, G6, E1, stage 11).
- `review/round-36/decision.md`; `review/round-37/handoff.md`;
  `review/round-37/audit-lead.md`, the only report of this round.
- `tmp/remote/billet-win-20261212-164602.log`,
  `tmp/remote/billet-mac-20261212-164602.log`;
  `gh run view 48983916263 --log-failed`.
- `git show v1.5.0:loop/bin/loop`, lines 4505-4540, 5300-5370,
  6163-6250, 6395-6424, 6678-6685, 7226-7300.
