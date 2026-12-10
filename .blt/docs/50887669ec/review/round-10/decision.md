# Decision: B129, round 10

## Verdict

changes needed

## Changes

Still stage 2 (`status`, `report`); stage 3 waits (Q3). The only report
used is `audit-lead.md` of this round. D1-D5 of round 09 are done
(goldens recorded, mutants M1, M6, M13-M18 caught). No commit, install
or push of the issue branch; the push to `b129-ci` of D3 is allowed.

### D1 (P3) lead-1: split notes on `\n` only

- Change: the notes text of `blt show --json` is split on `\n` only,
  as 1.5.0 does with `grep` and `awk` (a `\r` stays part of the line).
- Where: each `str::lines` on `issue.notes` in `src/loop/`, for example
  `src/loop/session_state.rs` (`contract_audit_decision`,
  `contract_audit_count`, `contract_audit_limit`),
  `src/loop/status.rs` (`pending_first`, `last_step`,
  `preparation_note`), `src/loop/issue.rs` (`role_note`).
- Done when: a recorded golden with the probe of lead-1 (note
  `... supervisor: contract audit: one more audit\r`) prints
  `  audits: 1 of 3` against the shell and the hand-off; with the mutant
  "notes split with `str::lines`" a golden fails.

### D2 (P3) lead-2: epoch -1 is not a good time

- Change: a time whose `timegm` result is `-1`
  (`1969-12-31T23:59:59Z`) is refused, as jq 1.7 `fromdateiso8601`
  refuses it (`invalid gmtime representation`): the session row is
  dropped; a transcript line with that `timestamp` gives the 1.5.0
  result.
- Where: `src/loop/report.rs` (`epoch` and its callers),
  `src/loop/report/transcript.rs`.
- Done when: a recorded `report` golden with the session rows of lead-2
  prints `1 session, wall time 5m00s` and no `lead` row against the
  shell and the hand-off; the transcript case is a recorded golden, or
  a written case with its reason in the handoff (E1 if only the jq
  error lines differ).

### D3 (P2) lead-3: CI run of the handoff tree

- Change: at the end of the round, push the worktree state as a temp
  commit to `b129-ci` (force push only there), run
  `gh workflow run ci --ref b129-ci`, and hand off at once with the run
  ID and commit in `handoff.md`.
- Where: `review/round-11/handoff.md`.
- Done when: the lead finds the run, its tree is the handoff tree, and
  it is green on Linux, macOS and Windows (also the round 09 Windows
  path fix, run 48519116923).

For all changes: the README gates, `cargo +1.89 test --locked`, and
`cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
pass; the handoff names every new written case with its reason.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

- lead-1 and lead-2: give the 1.5.0 result; no new allowed difference.
- lead-3: from round 11 the developer pushes to `b129-ci` and runs CI,
  as in the navigator note of 2026-12-10 12:10:58. "No push" of the
  round 09 decision is only for the issue branch.
- No contract point changed.

## Sources

- `blt show B129` (Done when 2-4, Q3, QA, QB, navigator notes);
  `architecture.md` (stage 2); `review/round-09/decision.md`;
  `review/round-10/handoff.md`; `review/round-10/audit-lead.md`.
