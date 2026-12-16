# Decision: B158, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Finish after all accepted commits reach main

- Change: Keep the saved base of the accepted change when checking it on main after a fast-forward. Check the full accepted change, not just the last two commits.
- Where: `src/loop/close/proof.rs:217`, `src/loop/close.rs:630`.
- Done when: Accept a branch with two commits and one new file. Commit that file, fast-forward main, run `close --finish` and check that the issue is closed and all three commits are on main. Also check that `close` still refuses a different change.

### D2 (P1) Keep the decision, handoff and issue in step

- Change: Save acceptance as one recoverable change. Start again after a stop without manual file edits. Do not report a clean refusal if part of the change was saved.
- Where: `src/loop/accept.rs:526`, `src/loop/accept.rs:574`, `src/store.rs:717`.
- Done when: Test both accept cases with a write failure after rename and a stop before the issue write. After recovery, the old state is intact or the new decision, round and note are all present. A retry makes no extra round or note.

### D3 (P1) Refuse when Git cannot compute the fingerprint

- Change: Use a checked fingerprint for `accept`. Do not write a round from the output of a failed Git command. Keep the public `fingerprint` output and exit code promised in B.
- Where: `src/loop/accept.rs:311`, `src/loop/accept.rs:537`, `src/loop/fingerprint.rs:15`.
- Done when: Force `git diff --binary` to fail while the other commands work. `accept` exits 2 with `Next:` and does not change the issue or its documents.

### D4 (P1) Refuse a cherry-pick with unresolved paths

- Change: Refuse to accept an unresolved index, even when the failed cherry-pick left no operation marker.
- Where: `src/loop/accept.rs:288`.
- Done when: A real `git cherry-pick --no-commit` conflict leaves `git ls-files -u` entries. `accept` exits 2 with `Next:` and does not change the issue, documents or index.

### D5 (P1) Do not hide a dirty submodule

- Change: Refuse if the fingerprint counts dirty files inside a submodule that the saved Git tree and `close` cannot carry. In `Next:`, ask the person to commit or remove the submodule edits. List a changed, clean submodule commit as `M`.
- Where: `src/loop/accept.rs:340`, `src/loop/close/git.rs:230`.
- Done when: A dirty submodule with a changed fingerprint causes exit 2 with `Next:` and no new round. After a commit inside the submodule, `accept` lists `M sub`.

### D6 (P2) Require a handoff that close can read

- Change: Treat an empty handoff or a handoff with no code location or fingerprint as missing for acceptance. Use the same code fields that `close` needs.
- Where: `src/loop/accept.rs:203`, `src/loop/accept.rs:477`.
- Done when: `accept --no-audit` with an empty `handoff.md` exits 2 with `Next:` and does not add a decision or note; a valid handoff still works.

### D7 (P2) Stop for an audit run by hand

- Change: Do not accept while `status` shows an extra audit in progress by hand. Keep the checks for managed audit sessions.
- Where: `src/loop/accept.rs:40`, `src/loop/accept.rs:522`.
- Done when: Start `audit ID --extra` by hand, confirm it is in progress in `status`, and run `accept` on a changed accepted round. It exits 2 with `Next:` and no file change.

### D8 (P3) Name each untracked path without loss

- Change: Show untracked path bytes in a form that keeps distinct names distinct. Keep one line per path and the limit of ten.
- Where: `src/loop/fingerprint.rs:51`.
- Done when: On Unix, create two untracked paths that differ only in invalid UTF-8 bytes. Each warning identifies one path. The fingerprint stdout and exit code stay the same.

## Rejected points

| Point | Reason |
| --- | --- |
| None. | No other reports or findings to reject. |

## Decided by the person

No change to the contract was approved. The person asked for one full audit.

`lead-8` needs a choice. For an unchanged round with `accepted with notes`, A
says `Next: blt-loop close ID`, but `close` refuses that verdict and A also
says it has no other change. Advice: keep `close` as is. In A, Case 2, use
`Next: blt-loop audit ID` for `accepted with notes` in the equal-fingerprint
refusal. Keep `Next: blt-loop close ID` for `accepted`. Do not change this
point without the person's yes.

## Sources

- `blt show B158` (contract, hash `0207b5edcf49f9f0`).
- `handoff.md` and `audit-lead.md`, round 01. No extra auditor reports.
- D1 through D7 cover `lead-1` through `lead-7`, in order. D8 covers
  `lead-9`. `lead-8` stays open for the person's choice.
