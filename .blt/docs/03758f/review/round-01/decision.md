# Decision: B46, round 01

## Verdict

changes needed

## Changes

### D0 (P2) Rebase the work on the current main first

- Change: in the worktree, run `git rebase --autostash main` before the other changes. Resolve the conflicts with B45 and keep both: `closed` keeps `archive_next` in `next_step`; `audit ID` on a closed issue keeps the archive auditor; the contract-role refusal on a closed issue prints `Next: $(next_step)`; the `role_dev` and `role_work` refusals keep their `Next:` lines; usage keeps `audit ID...` and `close ID...`. (lead-2)
- Where: `/config/workspace/Billet-b46`; `crew/bin/crew`, `crew/README.md`, `tests/cli.rs`.
- Done when: `git merge-base HEAD main` prints the current `main` HEAD; the B45 tests and the B46 tests pass together.

### D1 (P1) Contract roles work on blocked issues and refuse deferred issues clearly

- Change: in `contract_claim`, claim an `open` issue with `blt claim ID --by ROLE --force`, so open blockers do not stop the designer, the architect or the contract auditor. For an issue with a defer date, crew refuses before the claim with its own message and `Next: a person clears the defer (blt defer ID --clear)`. `status` and `Next:` do not offer `designer`, `architect` or `audit` for a deferred issue. (lead-1)
- Where: `crew/bin/crew` (`contract_claim`, `contract_gate`, `open_next`); `crew/README.md`; `tests/cli.rs`.
- Done when: tests show that `blt-crew designer`, `architect` and `audit` start on an `open` issue with an open blocker and claim it, and that after the role unclaims, the issue is still blocked; and that on a deferred issue they exit 2 with the crew message and the `Next:` line, and `status` does not name them.

### D2 (P3) Test that only a ready note ends a "first:" wait

- Change: add a test where a later `designer:` note that is not `design ready:` (and an `architect:` note that is not `contract ready:`) keeps `Next:` on that role and keeps `blt-crew dev ID` refused. (lead-3)
- Where: `tests/cli.rs`, near the `before_ready` checks.
- Done when: the mutant "any `designer:` note ends a `designer first:` wait" in `pending_first` fails this test.

### D3 (P3) Put the lead's step 6 in run order

- Change: write step 6 of `crew/roles/lead.md` as short sentences in run order: "If the person chooses the architect or designer first, run `{{BLT}} note {{ID}} --by lead "<role> first: <one line>"`. Then run `{{BLT}} rework ...`." Keep the rest of the step. Use short, simple Basic English with one meaning. (lead-4)
- Where: `crew/roles/lead.md`; tests that check this text.
- Done when: the step names the note before `rework`; the gates pass.

### D4 (P3) Write the handoff in English

- Change: write the round 02 handoff, and every later one, in English. Do not change the round 01 handoff.
- Where: `.blt/docs/03758f/review/round-02/handoff.md`.
- Done when: the round 02 handoff is in English.

## Rejected points

| Point | Reason |
| --- | --- |
| `crew/SKILL.md` not changed | It has no proposal text; nothing to change. |
| Extra `Next:` cases added by the developer | They agree with the contract and fill its gaps. |
| Take-over with `blt unclaim` + `blt claim` | `blt` does not let a claimed issue be claimed again; crew reports a failed second step. |
| Contract audit does not take a `dev` claim | The contract names only `open` issues and contract-role claims for it. |
| Supervisor note "the issue was already claimed" | Matches the new step 1. |

## Decided by the person

- D0 to D4: fix in round 02.
- D1 changes contract item 1 ("work only on issues that are not `proposed`, `review` or `closed`"): open blockers do not stop the contract roles, and a deferred issue is refused with a `Next:` line to clear the defer. The description is not updated; this decision holds the change.
- Rule for every change: write text for agents in simple Basic English, with as few tokens as possible, clear and with one meaning.

## Sources

- `.blt/docs/03758f/review/round-01/audit-lead.md` (lead, findings lead-1 to lead-4).
