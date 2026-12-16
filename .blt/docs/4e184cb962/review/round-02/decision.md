# Decision: B158, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Use the same code in the handoff and close

- Change: Do not put edits hidden by the real index in the accepted tree. Keep tracked, staged and untracked code in step with the fingerprint and the closer's commit.
- Where: `src/loop/close/git.rs:193-217,229-263`, `src/loop/accept.rs:411-434`, `src/loop/close/proof.rs:160-180`.
- Done when: After saving the accepted tree, mark a tracked file `assume-unchanged`, edit it and edit another tracked file. `accept` lists only the visible edit. The closer commits it and can finish without accepting the hidden edit.

### D2 (P1) Give the same next step as status

- Change: For an unchanged fingerprint, use `audit` for `accepted with notes` and `close` for `accepted`. Do not change which verdicts `close` accepts.
- Where: `src/loop/accept.rs:391-400`, `tests/cli.rs:41291-41298`.
- Done when: Test both verdicts. Each exits 2, prints the same next command as `status`, and changes no files.

### D3 (P1) Keep file names out of the Git operation check

- Change: Use Git to tell if an operation is in progress. Do not let the text of a path count as a merge, a rebase or a cherry-pick.
- Where: `src/loop/accept.rs:231-263`.
- Done when: A staged file named `You are currently rebasing.txt` does not stop acceptance. The real operation and unresolved index tests still pass.

### D4 (P1) Accept an untracked path with LF

- Change: Use the full NUL-terminated name when checking paths from Git. Keep the public fingerprint stdout and exit code compatible with the contract, and keep failing closed on real Git errors.
- Where: `src/loop/fingerprint.rs:132-166`.
- Done when: Add an untracked file with a real LF in its name after acceptance. `accept` lists it as one path, the new handoff matches the public fingerprint, and the Git failure test still passes.

### D5 (P1) Use the same registry as status

- Change: Find the registry that `status` uses, even when the main checkout name contains LF. Do not read Git files to find it.
- Where: `src/loop/accept.rs:513-534`, `src/store.rs:316-342`.
- Done when: In a linked worktree whose main checkout name ends in LF, `status` reads a review handoff and `accept --no-audit` writes one decision and one note in that same registry.

### D6 (P2) Do not change another issue on refusal

- Change: A refusal for the issue named in `accept` must not finish a pending save for a different issue. Keep recovery for the pending issue.
- Where: `src/loop/accept.rs:522-557`, `src/store/review_write.rs:145-158`.
- Done when: Stop a save for B1 before the issue write. An `accept` of open B2 exits 2, prints `Next:` and leaves the full registry unchanged. A retry for B1 finishes the save with one note and no extra round.

## Rejected points

| Point | Reason |
| --- | --- |
| None. | All six lead findings need a change. No extra reports. |

## Decided by the person

No new contract change in this round. The choice on round 01 `lead-8` is
already in the contract: for an unchanged fingerprint, follow `status`;
keep the closer verdict rules. D2 applies that choice. All other changes
are within A. No design or architecture step is needed.

## Sources

- `blt show B158` (contract, hash `963b166ea436a09e`).
- `handoff.md` and `audit-lead.md`, round 02; `decision.md`, round 01.
- `status` showed only the round 02 lead report. D1 through D6 take
  `lead-1` through `lead-6`, in order.
