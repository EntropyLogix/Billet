# Handoff: B71, round 01

## Summary

The `work` header now shows the work done before the run: `Designer:`, `Architect:` and `Contract audit:` (verdict, time of the contract-auditor note, later designer or architect notes, or `none`). The supervisor role treats work done by hand as done. After a contract audit with `changes needed`, `Next:` names only the roles that wrote the contract; with both, the owners of the findings (`- Owner:` line). Docs and tests are updated.

## Changes

- `loop/bin/loop`:
  - `role_work` (line 3200 and on): after `Running sessions:`, before `Preparation:`, prints `Designer: reviewed (NOTE)` / `not reviewed`, `Architect: ...` the same way, and `Contract audit: ...` from the new `contract_audit_state` (line 318). Forms: `none`; `VERDICT (contract-auditor TIME); no later designer or architect note`; `VERDICT (contract-auditor TIME); later note: architect` / `later notes: designer, architect`; `VERDICT (no contract-auditor note: the order is not known)` when the file exists without a note. The order comes from the order of notes.
  - `open_next`: claimed by the contract auditor with `changes needed` now calls `contract_changes_next` (line 286): only designer note -> `blt-loop designer ID (the designer wrote the contract)`; only architect note -> `blt-loop architect ID (...)`; both -> owners from `- Owner: designer` / `- Owner: architect` lines in `## Findings` (`finding_owners`, line 311; exact value, lines in other sections do not count), designer first; both notes and no owner line -> both roles with `(no finding names an owner)`; no note -> `change the contract by hand and run blt unclaim ID`.
  - The contract auditor header has a new line `Contract by: designer, architect | designer | architect | the person` (line 976), so the auditor knows when to fill `Owner:`.
  - `prepared_for` / `prepared_audit` know the new value `done by hand` from the preparation note (dev header and `status` show `done by hand`).
- `loop/templates/contract-audit.md`: each finding has `- Owner: designer | architect`.
- `loop/roles/contract-audit.md`: step 3 says to fill `Owner:` only when `Contract by:` names both, else to delete the line.
- `loop/roles/supervisor.md`: step 1 is also for an issue claimed by the designer, the architect or the contract auditor (a hand-run contract audit with `changes needed` keeps its claim). Rules for work done by hand, `done by hand` in the note, "run the chosen roles that are not done". Step 2: run the roles that `Next:` names, designer first; when `Next:` says to change the contract by hand, show the findings and ask the person.
- `loop/README.md`: Supervisor part (new header lines, rules for work by hand, claimed case), contract audit part (`Next:` names only the writers, `Owner:`, `Contract by:`), and the `Next:` table (four rows in place of one).
- `tests/cli.rs`: two new tests, one new case in `loop_shows_the_contract_audit_decision`, the `Owner:` field in the template check, and the old expected texts changed to the new rules.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `work` header: `Designer:`/`Architect:` with `reviewed (NOTE)` or `not reviewed`, before the rules | `tests/cli.rs:11634` (all `not reviewed`, `Contract audit: none`), `tests/cli.rs:11641` (`Architect: reviewed (B.. ...: contract ready: split)`), `tests/cli.rs:11666` (`Designer: reviewed`); the header is the part before `--- instructions ---` (`header` closure) |
| `Contract audit:` with verdict, later notes, or `none` | `tests/cli.rs:11645` (`none`), `:11649` and `:11653` (`changes needed`, no later note), `:11662` (`later note: architect`), `:11670` (`later notes: designer, architect`), `:11676` and `:11680` (`no findings`, no later note), `:11703` (report without note), `:11689` (the line is before `Preparation:`) |
| Done when 1: architect note, no contract audit -> header shows `Architect: reviewed (...)`, supervisor does not start the architect | header: `tests/cli.rs:11641`; supervisor rule "A designer or architect with `reviewed` is done..." checked at `tests/cli.rs:11711`. That an agent follows the rule is not verified (prose only). |
| Done when 2: `changes needed` later than architect note -> architect again, then contract audit | header gives `changes needed ...; no later designer or architect note` (`tests/cli.rs:11649`, `:11653`); rule "unless `Contract audit:` says `changes needed` and has no later note of that role" (`tests/cli.rs:11711`) and "A contract audit that ran and is not done is needed" (`tests/cli.rs:11713`). Session start of the architect in a new run: allowed by `repeat_allowed` (no earlier session in the run), unchanged code, not tested again. Agent behaviour not verified. |
| Done when 3: architect note later than `changes needed` -> contract audit, not architect | header `later note: architect` (`tests/cli.rs:11662`); rules at `tests/cli.rs:11711`, `:11713`. Agent behaviour not verified. |
| Done when 4: `no findings` later than every note -> developer | header `no findings ...; no later designer or architect note` (`tests/cli.rs:11676`, `:11680`); rule at `tests/cli.rs:11712`. Agent behaviour not verified. |
| Done when 5: `Next:` after `changes needed` for each case | `tests/cli.rs:11724` `loop_contract_audit_next_names_the_contract_writers`: no note (`:11734`), only designer (`:11740`), only architect with a designer owner line (`:11746`, owner ignored), both with owner architect (`:11752`), both with owner designer (`:11758`), both owners (`:11764`), placeholder owner and `Owner:` in `## Sources` (no owner, both named). Also `tests/cli.rs:8071` (both notes, template finding). |
| `Owner:` filled only when both have a note | template field `tests/cli.rs:8015`; `Contract by:` header line and the role rule checked in `loop_contract_audit_next_names_the_contract_writers` for every case |
| Supervisor runs the roles that `Next:` names; by-hand case asks the person | prose checked at `tests/cli.rs:11715`-`11716` |
| Note records what was done by hand | note form `contract audit <needed\|not needed\|done by hand>` checked at `tests/cli.rs:11714` and `:11407` (`loop_session_starts_the_contract_auditor`); `done by hand` shown by `status` and `dev` (`tests/cli.rs:11579`) |
| README Supervisor and contract audit parts | `loop/README.md` diff; `loop_shows_people_only_the_usage_forms` passes (only usage forms in commands) |
| Tests cover the new header lines and each `Next:` case | the two new tests above |
| Gates | see Checks run |

## Checks run

- `cargo fmt --check`: no output, exit 0.
- `cargo clippy --locked --all-targets -- -D warnings` (run as `cargo clippy -q --all-targets -- -D warnings`): no output, exit 0.
- `cargo test --locked -q`: lib 11 passed, cli 174 passed, 0 failed.
- `sh -n loop/bin/loop`: exit 0.
- `cargo package --locked --allow-dirty`: exit 0 (release checklist, not a gate).

## Disputed

- The contract says the `work` header shows "the same preparation lines as the `dev` header". I did not add `Contract audit:` to the `dev` header; it is listed under the `work` header only. The `work` `Designer:`/`Architect:` lines have only `reviewed (NOTE)` / `not reviewed`, as the contract says; the supervisor decision stays in the `Preparation:` line.
- Both notes and no `Owner:` line (the auditor did not fill it): the contract does not say. `Next:` names both roles, designer first, with `(no finding names an owner)`.
- `Contract audit:` when `contract-audit.md` exists but there is no contract-auditor note: the order is not known, and the header says so.
- Supervisor step 1 now also covers an issue claimed by the designer, the architect or the contract auditor. Without it, a hand-run contract audit with `changes needed` (which keeps its claim) gives "the issue was already claimed", and Done when 2 and 3 cannot happen.
- New value `done by hand` in `prepared_for` / `prepared_audit`, so `dev` and `status` do not show `not decided` for the note form from the contract.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b71
Branch: b71-let-the-supervisor-see-preparation-done-by-hand
Fingerprint: HEAD d82dc1aa25c95c8141ed9cfeccfe46ebfbe2ed3b diff ad7e950512fd untracked e69de29bb2d1
