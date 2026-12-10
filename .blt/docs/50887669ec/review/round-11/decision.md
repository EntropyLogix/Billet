# Decision: B129, round 11

## Verdict

changes needed

## Changes

Still stage 2 (`status`, `report`); stage 3 waits (Q3). The only report
used is `audit-lead.md` of this round. D1 and D2 of round 10 are done
(recorded goldens; mutants M1, M2, M6-M8 caught); D3 is done in part:
the CI run is of the handoff tree, but it is red on Windows (D1 below).
No commit, install or push of the issue branch; the push to `b129-ci`
stays allowed (round 10 D3).

### D1 (P1) lead-1: Windows CI green

- Change: `normalizer_matches_canonical_nonverbatim_spelling` asserts
  what the normalizer must give: the root replaced, the rest of each
  word as printed (for `{plain}\work\h` that is `<case>\work\h`).
- Where: `tests/loop_golden.rs:1397`.
- Done when: a CI run of the handoff tree on `b129-ci`, named in
  `handoff.md` (run ID and commit), is green on Linux, macOS and
  Windows.

### D2 (P3) lead-2: epoch -2 is not a good time

- Change: a time whose `timegm` result is `-2`
  (`1969-12-31T23:59:58Z`) is refused as jq 1.7 refuses it (`mktime
  not supported on this platform`), as for `-1`: the session row is
  dropped; a transcript line with that `timestamp` gives the 1.5.0
  result.
- Where: `src/loop/report.rs` (`epoch`), used by `e` and by
  `src/loop/report/transcript.rs` (`e_timestamp`).
- Done when: recorded goldens like `report/stamp-minus-one` and
  `report/transcript-minus-one`, with `1969-12-31T23:59:58Z`, pass
  against the shell and the hand-off (`1 session, wall time 5m00s`, no
  `lead` row; `n/a` token counts); with the mutant "refuse only `-1`"
  both fail.

### D3 (P3) lead-3: goldens for a CR in printed notes

- Change: recorded goldens in which a note line ends in a CR before
  its `\n`: a supervisor `preparation:` note in `status`, an archivist
  or archive-auditor note in `status` of a closed issue, and a
  contract-auditor `contract audit:` note in `report`.
- Where: `tests/golden/loop/status/`, `tests/golden/loop/report/`; the
  code is `preparation_note`, `archive_last_note`
  (`src/loop/status.rs`) and `report_verdicts` (`src/loop/report.rs`).
- Done when: each new case passes against the shell and the hand-off;
  each of the mutants "`preparation_note` splits with `str::lines`",
  "`archive_last_note` splits with `str::lines`" and
  "`report_verdicts` splits with `str::lines`" fails a golden.

For all changes: the README gates, `cargo +1.89 test --locked`, and
`cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
pass; the handoff names every new written case with its reason.

## Rejected points

| Point | Reason |
| --- | --- |
| M4 (`role_note` with `str::lines`) | Equivalent mutant: only `.is_some()` uses it; a CR cannot change the result. The same for `pending_first` and `last_step`. |

## Decided by the person

- lead-2: the decision of round 10 for lead-2 ("give the 1.5.0
  result; no new allowed difference") covers `-2` too; no new question.
- No contract point changed.

## Sources

- `blt show B129` (Done when 2-4, Q3, QA, QB, navigator notes);
  `architecture.md` (stage 2); `review/round-10/decision.md`;
  `review/round-11/handoff.md`; `review/round-11/audit-lead.md`;
  CI run 48560922586 (job 149202733196).
