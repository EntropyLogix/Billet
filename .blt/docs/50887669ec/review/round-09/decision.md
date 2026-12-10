# Decision: B129, round 09

## Verdict

changes needed

## Changes

Stage 2 (`status`, `report`) and the Windows normalizer fix. The only
report used is `audit-lead.md` of this round. All findings are fixed in
this stage; stage 3 waits (Q3). No commit, push or install from the
branch.

### D1 (P2) lead-1: B138 goldens outside an active supervisor run

- Change: add recorded cases where a role that `session start` would
  refuse (for example a done `designer` session, and the contract audit
  limit) is still listed in `Next:`: with no run, with a stopped run, and
  with a running `kind=one` run.
- Where: `tests/golden/loop/status/supervisor-next/` (or a new
  `status/` case), recorded from `v1.5.0`.
- Done when: the cases pass against the shell and the hand-off; with the
  mutant "drop `sup &&` in `open_optional_next`" and the mutant "drop
  `&& self.run_kind() != "one"` in `active_supervisor_run`", each fails a
  golden (build `blt-loop` first, then run the tests).

### D2 (P2) lead-2: read lines as 1.5.0 does

- Change: documents, handoffs and question files give the same bytes as
  1.5.0: split on `\n` only (a `\r` stays part of the line), read bytes
  (a non-UTF-8 file is not skipped), and count questions as
  `cat questions/*.md | grep -c '^## Question$'` does (a last line with
  no `\n` joins the next file).
- Where: `src/loop/issue.rs` (`verdict`, `section`, `items`, `value`),
  `src/loop/status.rs` (`recorded`, `code_state`),
  `src/loop/report.rs` (`report_questions`), and each other reader in
  `src/loop/` that uses `str::lines` or `read_to_string` on a file.
- Done when: recorded goldens with CRLF `decision.md`, `audit-*.md` and
  `handoff.md` (`status ID`, `status ID N`) and with the three question
  cases of lead-2 (`report ID`) pass against the shell and the hand-off.

### D3 (P3) lead-3: session times as 1.5.0 reads them

- Change: a time is read as `(.[0:19] + "Z") | fromdateiso8601` with
  jq 1.7 on Linux: day up to 31 in every month, rolled over (`02-31` is
  3 March), second up to 60 (and 61, if glibc takes it), leading spaces
  and one-digit fields where glibc `strptime` takes them.
- Where: `src/loop/report.rs` (`valid_stamp`, `epoch`).
- Done when: a recorded `report` golden with `2026-02-31T10:00:00Z` and
  `2026-01-01T23:59:60Z` passes against the shell and the hand-off.

### D4 (P3) lead-4: contract audit count for any JSON value

- Change: the key of a `contract-audit` row is built as jq builds
  `"\(.session // "")\t\(.started // "")\t\(.question // "")"` for any
  JSON value (number, `true`, `false`, object), and the row is counted
  as in 1.5.0.
- Where: `src/loop/session_state.rs` (`contract_audit_count`).
- Done when: a recorded `status` golden with the two rows of lead-4
  prints `  audits: 2 of 3` against the shell and the hand-off.

### D5 (P2) lead-5: missing-tool refusals of status and report

- Change: add recorded calls with no `blt` and with no `git` on `PATH`
  for `status` and `report`.
- Where: `tests/golden/loop/status/refusals`,
  `tests/golden/loop/report/refusals` (or a new `unix-` case).
- Done when: the four calls pass against the shell and the hand-off.

For all changes: the README gates, `cargo +1.89 test --locked`, and
`cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
pass; the handoff names every new written case with its reason.

## Rejected points

| Point | Reason |
| --- | --- |
| M8 (touching spans `<=` to `<`) | Equivalent mutant: the sums do not change. |

## Decided by the person

All of lead-2, lead-3 and lead-4 are fixed to give the 1.5.0 bytes; no
new allowed difference. No contract point changed.

## Sources

- `blt show B129` (Done when 2-4, Q3, QA, QB); `architecture.md`
  (P5, G2-G5, E1-E6, stage 2); `review/round-08/decision.md` (D1);
  `review/round-09/handoff.md`; `review/round-09/audit-lead.md`.
