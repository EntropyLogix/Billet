# Decision: B96, round 02

## Verdict

changes needed

## Changes

### D1 (P2) The test must catch a key space smaller than 40 bits (finding 2-1)

- Change: Make the test of new keys fail when any hex position of the key is always `0`, for example: each of the ten positions is not `0` in at least one of the generated keys. Keep `new_keys_use_all_forty_bits` (or its new form) failing for the round-01 mutant too.
- Where: `src/ident.rs` tests (`new_keys_use_all_forty_bits`), product line `src/ident.rs:123`.
- Done when: in a copy, each of these mutants at `src/ident.rs:123` (format stays `{:010x}`) makes the test fail: `0x0f_ffff_ffff`, `0x00ff_ffff`. The handoff gives the command (`cargo test --locked -q --lib new_keys`) and the result for each.

### D2 (P3) Release notes warn about the hint of an older `blt check` (finding 2-2)

- Change: In `packaging/notes/v1.4.4.md`, section "Older blt", say that `blt check` of 1.4.3 and older reports a ten-character key as invalid with the hint "fix the file or restore it from version control", and that this hint is wrong for such a file: do not edit or restore it; install `blt` 1.4.4 or later. Basic English, wrapped like the rest of the file.
- Where: `packaging/notes/v1.4.4.md:8-13`.
- Done when: the notes have this warning; the handoff quotes it.

## Rejected points

| Point | Reason |
| --- | --- |
| Probe of `v1.0.0` and `v1.3.1` by an auditor | Not a finding: the handoff says they were probed, and the 1.4.3 probe of two auditors agrees with it. Kept under "Not verified". |
| Uppercase ten-character keys refused (report 2, "Not verified") | Same as six-character keys before; the contract keeps the other key rules. No change. |

## Decided by the person

No question asked in this round: both changes are inside the contract. No contract point is changed.

## Sources

- `.blt/docs/1d3cfa/review/round-02/handoff.md`
- `.blt/docs/1d3cfa/review/round-02/audit-2.md`: 2-1 accepted (D1), 2-2 accepted (D2)
- `.blt/docs/1d3cfa/review/round-02/audit-lead.md`: no new findings; 2-1 and 2-2 reproduced
