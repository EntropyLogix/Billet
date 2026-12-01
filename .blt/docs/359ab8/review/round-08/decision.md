# Decision: B38, round 08

## Verdict

changes needed

## Changes

### D1 (P2) Test the order of the developer's first-role commands

- Change: Check the first-role block of the rendered developer prompt as one ordered block. Keep the person's choice, issue ID, reason, and stop rule in that check. Drop the weaker checks for separate command names that this replaces.
- Where: `tests/cli.rs` (`crew_roles_act_on_the_person_s_contract_decisions`); the block comes from `crew/roles/dev.md:21-26`.
- Done when: The test requires `blt unclaim`, `blt revise`, `blt note`, and `blt-crew status` in that order. `cargo test --locked --test cli crew` fails when the unclaim and revise lines are swapped (M19). The current command order does not change.

### D2 (P2) Test the full lead note

- Change: Check the full rendered `blt note ID --by lead "contract changed with the person's approval: <one line>"` command, with the current issue ID, in place of the weaker checks it covers.
- Where: `tests/cli.rs` (lead prompt checks); the command comes from `crew/roles/lead.md:19`.
- Done when: `cargo test --locked --test cli crew` fails if the lead note asks for `<a full transcript>` instead of `<one line>` (M17). The note command does not change.

### D3 (P2) Test the old revise rule and state the install need

- Change: Add a no-count revise case to the first-role test. Use fixed times: an older or tied ready note must keep the role in `Next:`; a later one must return `Next:` to approval. Say in the install guide that new revisions need the updated `blt` as well as the updated skill for same-second ordering. Keep the strict time rule for old entries.
- Where: `tests/cli.rs` (`crew_roles_act_on_the_person_s_contract_decisions`), `crew/README.md` (Install and first-role rule), `crew/bin/crew:263-266` (rule under test).
- Done when: `cargo test --locked --test cli crew` fails when the no-count comparison accepts ties (M18). The guide makes clear what happens if only the skill is updated. The existing same-second tests with a count still pass.

### D4 (P3) Point an early developer command to the selected role

- Change: When a proposed issue has a pending first role, keep the refusal but use the same next step as `status`. Do not tell the person to approve it first. Keep the normal refusal for a proposed issue with no pending first role.
- Where: `crew/bin/crew` (`role_dev`, proposed case), `tests/cli.rs` (first-role cases).
- Done when: Before the ready note, `blt-crew dev ID` exits 2 and its `Next:` line matches `blt-crew status ID` for both architect and designer. It does not ask the person to approve first.

## Rejected points

| Point | Reason |
| --- | --- |
| None | D1 to D4 cover all four findings. The five fixes from round 07 pass and need no further change. |

## Decided by the person

No contract or scope change went to the person. Keep the contract in `blt show B38`.

## Sources

- `blt show B38`, round 08 `handoff.md`, and round 07 `decision.md`.
- Round 08 `audit-lead.md`: findings `lead-1` to `lead-4`, command probes, seven passing gates, and the 19 mutants.
- `blt-crew status B38` listed no extra report for round 08.
