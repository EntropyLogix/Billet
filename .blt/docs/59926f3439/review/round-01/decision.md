# Decision: B182, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Test for collection at archive (lead-1)

- Change: add a test: a role started by hand (no session, no `stats` run), then `archive` and `archive --finish`. The record must be in `.blt/stats.jsonl`, and `stats --by agent` must show `by hand`.
- Where: `tests/cli.rs`; the call `crate::stats::sync_issue` at `src/loop/archive.rs:724`.
- Done when: the test fails with that call removed (mutant), and passes with it.

### D2 (P3) Keep lines the tool cannot read (lead-2)

- Change: a rewrite of `.blt/stats.jsonl` keeps every line it cannot read as a record, and keeps unknown fields of the records it reads, as they were. Or the tool refuses and says why.
- Where: `src/loop/stats.rs:356` (`read_records`), `src/loop/stats.rs:377` (`write_records`).
- Done when: a test appends a text line and a record with an extra field, changes a record, and finds both still in the file.

### D3 (P2) `stats` only reads (lead-3, contract point 3 changed by the person)

- Change: `blt-loop stats` writes no file. It counts rounds not yet in the stats file from their round documents, and shows them with the records of the file. The other commands that write records stay as they are (session end, archive). The by-hand test must not depend on `stats` to write the record.
- Where: `src/loop/stats.rs:1026` (`sync_all` before the read), `loop/README.md` (Stats section), `README.md`.
- Done when: new test from the contract: `blt-loop stats` leaves `git status` clean and shows a round that is not archived yet. Text in README says that `stats` only reads.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

- lead-1 and lead-2: rework.
- lead-3: `stats` only reads. The contract is changed with this approval: point 3 ends with "It only reads: it writes no file. Rounds not yet in the stats file it counts from their round documents." and "Done when" has a new test line before the test for the setting off. Contract points changed: 3 and "Done when". The update is made with `blt update`, and a note is on the issue.

## Sources

- `.blt/docs/59926f3439/review/round-01/audit-lead.md`
- `.blt/docs/59926f3439/review/round-01/handoff.md`
