# Decision: B287, round 02

## Verdict

accepted

## Changes

### D1 (P3) README: name the local file

- Place: `loop/README.md:145-146`.
- Exact change: `It is never read from a linked worktree or a contribution in receive.` became `The local file is never read from a linked worktree or a contribution in receive.`
- Proof: the current worktree has the new sentence. It names the local loop file and removes the ambiguity found in lead-1.

### D2 Contract point 3: limit the `--person` signature

- Place: `loop/roles/navigator.md:35-45`.
- Exact change: added `Use `--person` only for words the person asked you to send.` after the no-`--allow` rule.
- Proof: the current role text, `loop_navigator_role_text_and_docs`, and the navigate place and start snapshots contain the sentence. The surrounding paragraph still states that a person signature is a wish or information, never permission.
- This is the rule requested in the navigator note for item 6 of B268. It changes no B287 contract wording.

## Rejected points

None.

## Contract points changed by the person's decision

- Point 1, Basic English: D1 names the local file.
- Point 2, navigator channel length and rule coverage: the shortened paragraph remains in place.
- Point 3, chosen meanings: D2 makes the `--person` restriction explicit while preserving the person-signature rule.

## Sources

- `.blt/docs/783b60ded3/review/round-01/audit-lead.md`
- `.blt/docs/783b60ded3/review/round-01/decision.md`
- `.blt/docs/783b60ded3/review/round-02/handoff.md`

