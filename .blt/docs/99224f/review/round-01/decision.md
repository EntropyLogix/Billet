# Decision: B74, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Restore the rules lost when the language rule moved (lead-1)

- Change: put back, in one place that every role reads, the rule that roles add no sections to loop documents. Make the keep list of **Language** again cover names and report numbers, or say in `review.md` why one is not needed. In `review.md`, R1 and R7 say what was kept and what was dropped.
- Where: `loop/SKILL.md` **Language** (or `loop/roles/common.md`, with a reason in `review.md` if a role without `common.md` needs it); `.blt/docs/99224f/review.md`.
- Done when: `git grep -n "no sections" -- loop` prints one line in that place; a test in `tests/cli.rs` checks it; gates pass.

### D2 (P3) One meaning for "Read only" (lead-2)

- Change: the "Read only" sentence has one meaning: either "Billet state" is in the list with the exception for the registry commands the role names, or the exception names only the files under `Write:`.
- Where: `loop/roles/auditing.md:5-9`; the row C1 in `review.md`.
- Done when: the sentence names no exception for a thing not in its list; `review.md` C1 gives the final text; gates pass.

### D3 (P2) Record the contract change in `review.md` (lead-3)

- Change: the person took the length of the `loop/bin/loop` refusal messages and the `src/*.rs` error messages out of scope (contract changed). In `review.md` "Help and messages", say that this is out of scope by the contract, not "not read".
- Where: `.blt/docs/99224f/review.md` "Help and messages".
- Done when: `review.md` names the contract sentence; the handoff of round 02 has no "Not verified" for this point.

## Rejected points

| Point | Reason |
| --- | --- |
| Handoff "Disputed": rules for every role in `SKILL.md` | Accepted as done. `loop/bin/loop:3497-3498` starts each supervised role with `/blt-loop` or `$blt-loop`, so `SKILL.md` is in its context. |

## Decided by the person

- lead-1 and lead-2: fix both in the next round.
- lead-3: take out of the contract. Contract point changed: section "Change", new sentence after "Files: ...": "The length (order 4) of the refusal messages of `loop/bin/loop` and of the error messages in `src/*.rs` is out of scope." Updated with `blt update B74 --body -` after the person said yes; lead note added.

## Sources

- `.blt/docs/99224f/review/round-01/audit-lead.md` (the only report of this round).
- `.blt/docs/99224f/review/round-01/handoff.md`.
