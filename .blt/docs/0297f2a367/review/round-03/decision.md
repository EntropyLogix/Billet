# Decision: B301, round 03

## Verdict

accepted

## Changes

### D8 (P1) Keep registration all or nothing without writing `started`

- Change: `navigate` no longer writes `started`. Registration writes only
  `root` and `sessions`; `started` remains a read-only legacy source.
- Place: `src/loop/navigate.rs`, `src/loop/navigate/transcripts.rs`, and
  `tests/cli.rs`.
- Proof: `loop_navigator_start_writes_no_started_file` passes, including an
  existing `started` directory. `loop_navigator_registration_changes_nothing_when_a_write_fails`
  and both registration unit tests pass.

### D1 through D7

- Change: retain the accepted behavior from round 02 for list registration,
  one-project ownership, read-line placement, long-output warnings, hook day
  selection, image parts, and legacy ownership.
- Place: the files named in the round-02 decision.
- Proof: all focused tests and the full test suite pass. No code for these
  points changed in round 03.

## Rejected points

None. No contract point was rejected and no new contract text was approved.

## Sources

- `blt show B301`
- `.blt/docs/0297f2a367/review/round-03/handoff.md`
- `.blt/docs/0297f2a367/review/round-02/audit-lead.md`
- Focused navigator and hook tests named in the audit
- `cargo fmt --check`
- Native and Windows-target Clippy with `-D warnings`
- `cargo test -q --locked --no-fail-fast`
