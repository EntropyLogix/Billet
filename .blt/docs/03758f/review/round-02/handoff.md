# Handoff: B46, round 02

## Summary

Round 02 fixes D0 to D4 of `review/round-01/decision.md`. The work is
rebased on the current `main` (B45). Contract roles now take blocked `open`
issues with `blt claim --force` and refuse deferred issues before the claim.
The lead's step 6 is in run order. The work is still not committed.

## Changes

- D0: `git rebase --autostash main` in the worktree. Three conflicts, all in
  `crew/bin/crew`, resolved to keep B45 and B46:
  - `next_step`: `claimed | open) open_next`, `proposed)` approve line, and
    `closed) archive_next` from B45.
  - `role_contract`: `contract_gate` + `contract_claim`; `contract_gate`
    got a `closed)` case that prints `Next: $(next_step)`.
  - `audit` dispatch: B45 argument loop (`audit ID...`, `--extra`) kept;
    one-ID case is `proposed:* | open:* | claimed:<contract role>` →
    contract audit, `closed:*` → archive audit, else lead audit.
  - B45 archive refusal text "proposals and reviews take one ID" now says
    "open issues and reviews take one ID", because a proposal no longer
    takes a contract audit.
  - The autostash entry was dropped after the conflicts were resolved.
- D1: `crew/bin/crew`
  - `load` reads `DEFERRED` from `.readiness.deferred_until` of
    `blt show --json` (the same rule as `blt claim`: a date after today).
  - `contract_gate`: for `open` and `claimed`, a deferred issue is refused
    with "`ID is deferred until DATE: the ROLE works on issues that are not
    deferred.`" and `Next: a person clears the defer (blt defer ID --clear)`,
    before any claim.
  - `contract_claim`: both `blt claim` calls use `--force`, so open
    blockers do not stop the designer, the architect or the contract
    auditor. Blockers stay.
  - `open_next`: a deferred issue that is `open`, or claimed by a contract
    role, gives only `Next: a person clears the defer (blt defer ID --clear)`.
  - `crew/README.md`: blockers, `--force`, deferred refusal, and a new row
    in the `Next:` table.
- D2: `tests/cli.rs` `crew_roles_act_on_the_person_s_contract_decisions`:
  `before_ready` (status `Next:` and `dev` refusal) after an `architect:`
  note that is not `contract ready:` and after a `designer:` note that is
  not `design ready:`.
- D3: `crew/roles/lead.md` step 6 is now a short list in run order: first
  the `<role> first:` note (only if the person chooses it), then `rework`.
  The first wording ("If changes are needed and the person chooses …
  Then run rework") could be read as rework only in that case, so it was
  changed to two list items. To stay under the 250-word limit of the
  test, step 2 starts "Run" in place of "Then run".
- D4: this handoff is in English.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D0 base | `git merge-base HEAD main` and `git rev-parse main` both print `990b8ac563584be81be861b7cb88354e3cbb4e0e` |
| D0 B45 + B46 tests together | `cargo test -q`: 158 passed in `tests/cli.rs`, 0 failed |
| D0 closed: archive next kept | `crew_closed_next_steps_follow_archive_and_audit_state` passes (B45 test, not changed) |
| D0 contract role on closed prints `Next:` | `tests/cli.rs:8617` (`is closed: the {role} works on open issues.\nNext: none`) |
| D0 usage keeps `audit ID...`, `close ID...` | `crew/bin/crew --help` lines 5 and 9; `crew_shows_people_only_the_usage_forms` passes |
| D0 archive audit / close refusals on open | `tests/cli.rs:7367` and the `close` refusal next to it, with the B46 `Next:` line |
| D1 blocked issue: roles start and claim | `tests/cli.rs:8557` loop, `8578` (`Claim: claimed {id} as {by}`) for designer, architect, audit |
| D1 still blocked after unclaim | `tests/cli.rs` same loop: `blt claim --by dev` fails with "is not ready"; `readiness.ready == false`; `tests/cli.rs:8586` blocker still listed |
| D1 deferred: exit 2, message, `Next:` | `tests/cli.rs:8605` via `crew_refused` (checks exit code 2) for designer, architect, audit |
| D1 status does not name the roles | `tests/cli.rs` same test: status ends with the clear-defer `Next:` and has no `blt-crew designer/architect/audit` |
| D2 non-ready notes keep the wait | `tests/cli.rs:8386` + `before_ready` after it; `tests/cli.rs:8448` + `before_ready` after it |
| D2 mutants | Changing `pending_first` so any `designer:` note (and, in a second run, any `architect:` note) ends the wait: `crew_roles_act_on_the_person_s_contract_decisions` fails at `tests/cli.rs:8349` both times; the script was restored (`cmp` equal) |
| D3 note before rework | `crew/roles/lead.md` step 6; `tests/cli.rs:8524` |
| D4 | this file |

## Checks run

- `cargo fmt --check`: exit 0
- `cargo clippy -q --all-targets -- -D warnings`: exit 0
- `cargo test -q`: exit 0 (11 + 158 passed, 0 failed)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b46
Branch: b46-run-designer-and-architect-on-open-issues
Fingerprint: HEAD 990b8ac563584be81be861b7cb88354e3cbb4e0e diff 1f899c453bc6 untracked e69de29bb2d1
Change: f42fb1f92e70593d1a7872994440fa6d5298ee63
