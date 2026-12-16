# Decision: B159, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Refuse removal when a linked checkout has no main checkout

- Finding: `lead-1` accepted.
- Change: Do not treat a bare common directory named `.git` as a main checkout. When no main checkout can be found, refuse `remove` and do not use the branch copy or the parent of the bare directory. Keep the no-Git rule and the current `BLT_DIR` override.
- Where: `src/loop/issue.rs`, navigator CLI tests.
- Done when: A linked worktree of a bare repository named `.git` gives the same refusal for `show` and `remove`. Test `remove` with a failing Git shim and prove no call, success output or note, registry or Git index change.

### D2 (P1) Read the true 1.5.x close or move suffix

- Finding: `lead-2` accepted.
- Change: Read the final tool suffix without treating earlier text like ` (done ` or ` (moved to ` as the state. Keep the original thread text, dates and move link.
- Where: `src/loop/navigate/model.rs`, legacy CLI tests.
- Done when: A valid old moved thread with text `Keep (done later)` appears in history with the right original date, close date and move link. Reads do not write. A first edit preserves the same history.

### D3 (P1) Keep an old orphan separate from a new topic

- Finding: `lead-3` accepted.
- Change: Keep the fact that a 1.5.x thread has lost its topic before a write can give that name to a different topic. The orphan may attach only by an explicit thread move.
- Where: `src/loop/navigate/model.rs`, `src/loop/navigate/edits.rs`, legacy CLI tests.
- Done when: With an old done thread whose whole topic moved away, create an unrelated topic under the old name. The old thread appears in chapter history and `find`, not topic history. Reopen refuses without a write until a move gives it an open topic.

### D4 (P2) Give a usable next step for a bad target

- Finding: `lead-4` accepted.
- Change: Missing-prefix hints keep the action, kind and other arguments. A thread move hint for an old ID gives the new ID and a topic in the new ID's chapter, using a clear placeholder when the topic is not known.
- Where: `src/loop/navigate.rs`, `src/loop/navigate/edits.rs`, CLI refusal tests.
- Done when: The four prefix cases in `lead-4` keep their forms and any supplied result or number. The moved-ID hint names the new chapter for both arguments. Each refusal leaves files unchanged.

### D5 (P2) Keep topic summaries on one line

- Finding: `lead-5` accepted.
- Change: Refuse line breaks in `topic` summary text on create and update, including the Unicode line breaks refused by `close topic`.
- Where: `src/loop/navigate/edits.rs`, navigator CLI tests.
- Done when: A summary with U+2028 refuses on create and update. No topic or index bytes change. The one-line create and update forms still work. Run the README gates after all fixes.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All five findings are in the current contract. |

## Decided by the person

No new decision was needed. Keep the contract as written: same notes location with no Git for `remove`, 1.5.x support, explicit thread links and moves, usable command forms, and one-line summaries.

## Sources

- Round 02 `audit-lead.md`: only auditor report, `lead-1` through `lead-5`.
- Round 02 `handoff.md`, round 01 `decision.md`, B159, `design.md` and `architecture.md`.
