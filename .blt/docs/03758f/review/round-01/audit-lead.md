# Audit: B46, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD e66d2528d53e, diff a986d2ddedfe, untracked e69de29bb2d1). Audited in `/config/workspace/Billet-b46` as the diff against its base `e66d252` plus changes not committed. `main` is now `990b8ac` (B45 merged), see lead-2.

## Findings

### lead-1 (P1) Designer, architect and contract audit fail on a blocked or deferred open issue

- Where: `crew/bin/crew` `contract_claim` (`blt claim "$ID" --by "$1"` for `open`), used by `role_contract` and `role_contract_audit`.
- Problem: `blt claim` refuses an issue with an open blocker or a defer date, so the role stops with the raw `blt` error and no `Next:` line. At the same time `blt-crew status` of that issue says `Next: blt-crew dev ID, optionally after blt-crew designer ID, ...`. Design and architecture of work that waits for a blocker is a normal case, and before B46 the roles worked on such proposals.
- Reproduce: new registry; `A=$(blt add Blocker)`, `B=$(blt add Feature --dep $A)`, `D=$(blt add Later)`, `blt defer $D --until 2027-01-01`. `blt-crew designer $B` and `blt-crew audit $B` print `blt: issue B2 is not ready: blocked by B1`, exit 2; `blt-crew architect $D` prints `blt: issue B3 is not ready: deferred until 2027-01-01`. `blt claim $B --by designer --force` works (`--force` ignores blockers), `--force` does not help for a defer.
- Expected: the contract roles start on an `open` issue with open blockers. For a deferred issue, crew refuses with its own message and a `Next:` line (for example a person clears the defer with `blt defer ID --clear`), and `status` does not offer a role that will be refused.

### lead-2 (P2) The work is on an old base; `main` has B45 in the same functions

- Where: `crew/bin/crew` (`usage`, `next_step`, `role_dev` refusals, `role_proposal` → `role_contract`, `audit` dispatch), `crew/README.md`, `tests/cli.rs`.
- Problem: B45 (`c660388`, now on `main`) changed the same places: `next_step` has `closed) archive_next`, `audit ID` on a closed issue starts the archive auditor, `role_proposal` refuses a closed issue with `Next: $(next_step)`, `role_dev` and `role_work` refusals print `Next:`, usage has `audit ID...` and `close ID...`. The closer's `git rebase main` will conflict, and a plain resolution can drop B45 behaviour.
- Reproduce: `git merge-base HEAD main` in the worktree prints `e66d252`; `git log e66d252..main --oneline` shows `c660388` and `990b8ac`.
- Expected: the work sits on the current `main`, and both B45 and B46 behaviour stay: `closed` keeps the archive `Next:` lines, `audit ID` on a closed issue keeps the archive auditor, the contract-role refusal on a closed issue prints `Next: $(next_step)`.

### lead-3 (P3) No test that only a ready note ends a "first:" wait

- Where: `crew/bin/crew` `pending_first`; tests around `tests/cli.rs:8337`.
- Problem: a mutant that lets any `designer:` note (not only `design ready:`) end a `designer first:` wait passes all crew tests.
- Reproduce: in a copy, change the `designer: design ready:` pattern in `pending_first` to `designer: `; run `cargo test --test cli -- crew_review_loop crew_roles_act crew_linked_worktree crew_sessions crew_work`: 7 passed.
- Expected: a test where a later designer (or architect) note that is not a ready note keeps `Next:` on that role and keeps `blt-crew dev ID` refused.

### lead-4 (P3) The lead's step 6 gives the order of two commands backwards

- Where: `crew/roles/lead.md` step 6.
- Problem: "run `rework` ..., after `note ... "<role> first: ..."` if the person chooses ..." names the second command first. This is not short, simple Basic English with one meaning (the person's rule).
- Reproduce: read the step.
- Expected: two short sentences in run order, for example: "If the person chooses the architect or designer first, run `note ... "<role> first: <one line>"`. Then run `rework ...`."

## Verified claims

- Gates in the worktree: `sh -n crew/bin/crew` ok; `cargo fmt --check` exit 0; `cargo clippy -q --locked --all-targets -- -D warnings` exit 0; `cargo test -q --locked`: 11 + 154 passed, 0 failed.
- Item 1 (roles on `open`, claim, take-over, dev refusals, `first:` notes, no `revise` path): code read (`contract_gate`, `contract_claim`, `contract_holder`, `pending_first`, `role_dev`, dispatch); probe: `blt-crew designer` on an unblocked `open` issue prints `Claim: claimed B1 as designer` and the issue is `claimed` by `designer`. `src/commands.rs` `cmd_revise` no longer writes the `notes before revise` line. Mutants (tests `crew_review_loop`, `crew_roles_act`, `crew_linked_worktree`, `crew_sessions`, `crew_work`; unchanged copy passes 7):
  - `role_dev` ignores a claim held by a contract role: caught.
  - contract roles do not take over a claim held by `dev`: caught.
  - any designer note ends a `designer first:` wait: not caught (lead-3).
- Item 2 (contract audit): `crew/roles/contract-audit.md` checks design states, texts, interactions and accessibility, ends with the verdict note, unclaims on `no findings` and keeps the claim on `changes needed`.
- Item 3 (`Next:`): `open_next` read against the contract table; mutant: `changes needed` while the contract auditor holds the claim gives the "continues" line: caught.
- Item 4 (`work`): `crew/roles/supervisor.md` runs designer and architect on `open` and asks for approval only for a proposal; rework checks `Next:` first.
- Item 5 (docs): `crew/README.md` and `README.md` read in the diff. Role texts are short and clear, except lead-4.
- Handoff "Disputed": `crew/SKILL.md` has no proposal text (`grep -n -i proposal crew/SKILL.md` gives nothing), so no change is needed; the extra `Next:` cases, the take-over with `unclaim` + `claim`, the contract audit not taking a `dev` claim, and the supervisor note text agree with the contract.

## Not verified

- The take-over message when the second `blt claim` fails after `blt unclaim` (the previous claim is released): read in code, not probed.
