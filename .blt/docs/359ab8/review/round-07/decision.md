# Decision: B38, round 07

## Verdict

changes needed

## Changes

### D1 (P1) Do not count an old ready note in the same second

- Change: Keep the selected role in `Next:` until that role leaves its ready note for this revise. A timestamp tied with the revise does not show which came first. Do not fix this by rejecting every tie: a new note made after the revise in the same second must still count.
- Where: `crew/bin/crew:258-263`, `tests/cli.rs` (`crew_roles_act_on_the_person_s_contract_decisions`). Keep the README rule in sync if needed.
- Done when: A test sets up an old ready note before the new `<role> first:` revise, with both in the same second. `Next:` names the selected role. A fresh ready note from that role after the revise, also in the same second, changes `Next:` to approval. Test architect and designer. Do not depend on commands landing in the same wall-clock second.

### D2 (P1) Use the last revise even if its reason has more than one line

- Change: Find the last revise entry before checking whether it sends the issue to a role. A later ordinary multiline reason must not fall back to an older role-first reason.
- Where: `crew/bin/crew:251-256`, `tests/cli.rs`. Billet writes multiline reasons as `revised:` followed by quoted lines (`src/commands.rs:851-860`).
- Done when: A test with no ready notes runs an architect-first revise, approves the issue, and runs a new revise with `Needs more detail` and `No first role this time` on two lines. `Next:` is the normal approval step, not the architect step.

### D3 (P2) Test the full contract update command for both roles

- Change: Check the rendered update command, including the current issue ID and `--body -`, for the developer and lead.
- Where: `tests/cli.rs` (role checks near `:8152` and `:8248`); commands in `crew/roles/dev.md:16` and `crew/roles/lead.md:17`.
- Done when: `cargo test --locked --test cli crew` fails if `--body -` is changed to `--body OLD_TEXT` in either role on its own (M10, M11).

### D4 (P2) Test that the designer reason must start with its prefix

- Change: Add the designer case next to the architect case. Use a fresh issue without ready notes and revise it with `the designer first: wrong form`.
- Where: `tests/cli.rs:8224-8239`.
- Done when: `Next:` shows the normal approval step, and `cargo test --locked --test cli crew` fails if the designer case in `crew/bin/crew` matches `designer first:` anywhere in the reason (M12).

### D5 (P2) Test that the person chooses the first role

- Change: Check the rule in the rendered developer prompt that puts the unclaim and revise steps under the person's choice of the architect or designer first.
- Where: `tests/cli.rs` (developer role checks); `crew/roles/dev.md:21-25`.
- Done when: `cargo test --locked --test cli crew` fails if `If the person chooses the architect or designer first` is replaced by `If you choose the architect or designer first` (M13).

## Rejected points

| Point | Reason |
| --- | --- |
| None | All five findings in the lead report are covered by D1 to D5. The three round 06 changes pass and do not need more work. |

## Decided by the person

No scope or contract point went to the person. The contract in `blt show B38` stays as it is.

## Sources

- `blt show B38`, round 07 `handoff.md`, and round 06 `decision.md`.
- Round 07 `audit-lead.md`: two probes on real commands, all five passing gates, and 13 mutants. No extra auditor report was listed by `blt-crew status B38`.
