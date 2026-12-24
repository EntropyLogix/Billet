# Decision: B296, round 02

## Verdict

changes needed

## Changes

### lead-1 (P1) Preserve an unreadable old compact file during `--write` rollback

- Finding: `gate-1` from the gate report, confirmed by the lead.
- Change: Detect whether the compact file existed before the write independently of whether its bytes were readable. When draft removal fails, preserve that existing file and do not report success if restoration fails.
- Where: `src/loop/navigate/compact.rs`, `Action::Write` rollback.
- Done when: A forced failure with an unreadable old compact file keeps the old file and the draft, exits 2, and reports the restoration result. Existing readable-old and no-old cases keep passing.

### lead-2 (P2) Record the person's `Loaded before` contract decision

- Finding: `gate-2` from the gate report, confirmed by the lead.
- Change: The person approved the exact replacement for point [13] and the issue contract was updated with `blt update B296 --if-hash 3bbcb646b5e09ce8`.
- Exact replacement text:
  `The mark compact in Loaded before comes only from the loaded-days file, so it stays with --full, with an unreadable compact file, and when all sections fall back. The size of a day is what this load reads when it knows it. In Loaded before, a day kept compact is YYYY-MM-DD (N KB, compact) in a load without --full, where N is what this load would read for that day, including the normal size when the compact file is not used. In a --full load it is YYYY-MM-DD (compact). A day read now through its compact file is YYYY-MM-DD (N KB, compact) in Loaded now; a normal day is YYYY-MM-DD (N KB).`
- Where: B296 exact form [13].
- Done when: The developer implements this wording in `src/loop/navigate/load.rs`, `loop/README.md` and tests.

### lead-3 (P2) Report an unreadable stored draft

- Finding: `gate-3` from the gate report, confirmed by the lead.
- Change: Distinguish an absent draft from a draft that exists but cannot be read. Refuse with the draft path and read error, and do not print `Draft: none` for an existing unreadable draft.
- Where: `src/loop/navigate/compact.rs`, `Action::Write` and show output.
- Done when: Forced unreadable-draft tests assert the path and error for `--write`, and show output reports the unreadable file. Existing absent-draft and readable-draft behavior keeps passing.

## Rejected points

None.

## Decided by the person

The person chose to keep D1: `--full` reads no compact file. The compact marker in `Loaded before` always comes from the loaded-days file. Without `--full`, a kept compact day includes the current size, including the normal size on fallback. With `--full`, it is `DAY (compact)` without a size. The exact replacement text is recorded under lead-2 and in B296.

## Sources

- Round-02 gate report `.blt/docs/4fa74a6e23/review/round-02/audit-gate.md`.
- Round-02 handoff `.blt/docs/4fa74a6e23/review/round-02/handoff.md`.
- Round-01 decision `.blt/docs/4fa74a6e23/review/round-01/decision.md`.
- B296 contract and the person's answer in `.blt/docs/4fa74a6e23/questions/09-lead.md`.
