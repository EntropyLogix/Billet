# Decision: B159, round 08

## Verdict

changes needed

## Changes

### D1 (P1) Match star runs before an escaped slash

- Finding: `lead-1` accepted.
- Where: `src/loop/issue.rs`, navigator CLI tests.
- Change: With the current contract, let a whole run of two or more
  stars cross slashes before `\/`, but require that slash to be
  present. Keep the `**/` zero-part case and the limit for one star.
- Done when: The `gitdir` and `onbranch` cases from `lead-1` refuse as
  bare with exit 2, empty stdout, no Git call and no changes to
  notes, registries or indexes. Check the negative case too.

### D2 (P1) Keep the start byte of a descending range

- Finding: `lead-2` accepted.
- Where: `src/loop/issue.rs`, navigator CLI tests.
- Change: With the current contract, keep the start byte in a
  descending range and apply negation after matching the class.
- Done when: Both cases in `lead-2` agree with Git about whether
  to allow removal. Check exit, output, notes and the Git shim.

### D3 (P1) Skip includes with the nonmatching classes

- Finding: `lead-3` accepted.
- Where: `src/loop/issue.rs`, navigator CLI tests.
- Change: With the current contract, do not treat the nonmatches
  in `lead-3` as unknown.
- Done when: For each case, Git reports `false`, and `remove`
  changes only the intended notes and runs no Git. Keep the
  named class matches and nonmatches from round 07.

### D4 (P1) Skip include conditions that are false

- Finding: `lead-4` accepted.
- Where: `src/loop/issue.rs`, navigator CLI tests.
- Change: With the current contract, do not load an include for an
  unknown condition name or a `hasconfig:remote.*.url` condition
  that does not match. Do not fall back to branch notes when the
  main checkout is bare or unclear.
- Done when: Include the matching and nonmatching URL cases, plus
  the unknown names. Check the same path and result as Git for
  these cases, with no Git call by `remove`.

### D5 (P1) Read the false numeric values

- Finding: `lead-5` accepted.
- Where: `src/loop/issue.rs`, navigator CLI tests.
- Change: With the current contract, read numeric false values
  accepted by Git in the reproduced cases.
- Done when: Test quoted leading space and binary zero where Git
  accepts it. `remove` changes only the main notes with no Git
  call. Keep refusal on invalid values. Run all README gates.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All findings apply to the current contract. |

## Decided by the person

The person asked why Git is involved. `blt` is not involved in this
lookup. `blt-loop navigate remove` does not run Git, but the current
code reads `.git` and tries to match Git's lookup rules for linked
checkouts. The issue requires the same notes location from both
checkouts, and the architecture calls for reading the on-disk link.

Advice: do not add more Git config rules if the goal is no Git link
at all. Require `BLT_DIR` for `remove` and refuse before any write
when it is missing. Do not read `.git` for `remove`. This would
replace the default linked checkout lookup in the issue and the
Git-free lookup approach in the architecture. It would not change
the other navigator commands. No new contract text was approved.

## Sources

- Round 08 `audit-lead.md`: only auditor report, `lead-1` to `lead-5`.
- Round 08 `handoff.md`, round 07 `decision.md`, B159, `design.md`
  and `architecture.md`.
