# Handoff: B71, round 02

## Summary

Fixes D1 to D5 of the round-01 decision. The supervisor runs a designer or architect again only when `Next:` names it, and asks the person when `Next:` says to change the contract by hand (D1). New test checks cover the `Designer:` line source (D2), `later note: designer` (D3) and `done by hand` in the `dev` header (D4). The README paragraph is wrapped (D5). The round-01 work stays as it was.

## Changes

- `loop/roles/supervisor.md:40`-`45` (D1): the rule is now "A designer or architect with `reviewed` is done. Do not run it again, unless `Contract audit:` says `changes needed`, has no later note of that role, and `Next:` of `{{LOOP}} status {{ID}}` names that role. If `Next:` says to change the contract by hand, show the findings to the person and ask what to do; do not run the contract audit again."
- `loop/README.md` (D1): the new `work` header bullet in the Supervisor part says that the role runs again only when a later contract audit says `changes needed` and `Next:` names it, and that when `Next:` says to change the contract by hand, the supervisor shows the findings to the person and asks what to do.
- `loop/README.md` (D5): the contract audit paragraph (was line 361) is wrapped like the lines around it, and the next sentences are wrapped again.
- `tests/cli.rs`:
  - `loop_work_shows_preparation_done_by_hand` (D1): the rule list checks the new rule text in two parts and `" status {lone}` names that role."` (the `{{LOOP}}` path is not fixed in tests, so the check goes around it).
  - Same test (D2): `Designer: not reviewed` when only the architect has a note, and `: design ready: views)` after the designer note.
  - Same test (D3): after the `no findings` audit, a designer note `design ready: states`, then `Contract audit: no findings (contract-auditor ...); later note: designer`. The preparation check now looks for `); later note: designer\nPreparation: `.
  - `loop_shows_the_contract_audit_decision` (D4): for the `architect done by hand` note (no architect note), the `dev` header has `\nArchitect: done by hand (supervisor `.
- `loop/bin/loop`: not changed in this round.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 rule names `Next:` in "run it again" and asks the person for change by hand | `loop/roles/supervisor.md:40`-`45`; checked in `tests/cli.rs:11724` (`named`, the ` status {lone}` names that role.` part), `:11728` and `:11729` (rule text in the rendered `work` output) |
| D1 README | `loop/README.md:71`-`74` (`... says \`changes needed\` and \`Next:\` names it. When \`Next:\` says to change the contract by hand, the supervisor shows the findings to the person and asks what to do.`) |
| D2 `Designer:` comes from the designer note | `tests/cli.rs:11651` (`Designer: not reviewed` with only an architect note), `:11676` (`: design ready: views)`). Mutant `printf 'Designer: reviewed (%s)\n' "$ARCHITECT"` in `role_work` (`loop/bin/loop:3203`): `cargo test -q --test cli -- loop_work_shows_preparation_done_by_hand` fails (killed). Mutant with the condition also on `$ARCHITECT`: killed. |
| D3 `later note: designer` | `tests/cli.rs:11697`, `:11704`. Mutant `later = d && a ? "s: designer, architect" : a ? ": architect" : ""` (`loop/bin/loop:330`): `loop_work_shows_preparation_done_by_hand` fails (killed). |
| D4 `done by hand` in `dev` header | `tests/cli.rs:11606` in `loop_shows_the_contract_audit_decision`. Mutant `*"$1 done by hand"*) printf 'not reviewed, not asked'` (`loop/bin/loop:891`): the full `cli` suite fails; `cargo test -q --test cli -- loop_shows_the_contract_audit_decision` fails with `Architect: not reviewed, not asked (supervisor ...: preparation: designer not needed, architect done by hand, ...)` (killed). |
| D5 README width | `awk 'length > 100 && !/^\|/ {print FNR": "length}' loop/README.md` prints only `62: 105` (the command line) |
| Contract points from round 01 | unchanged; see `.blt/docs/706fbe/review/round-01/handoff.md`, Evidence. Line numbers in `tests/cli.rs` after line 11600 moved by up to about 20 lines. That an agent follows the supervisor rules is not verified (prose only). |
| Gates | see Checks run |

All mutants were made on the worktree file and the file was put back from a copy; `cmp` showed it the same as before.

## Checks run

- `cargo fmt --check`: no output, exit 0.
- `cargo clippy -q --locked --all-targets -- -D warnings`: no output, exit 0.
- `cargo test --locked -q`: lib 11 passed, cli 174 passed, 0 failed, exit 0.
- `sh -n loop/bin/loop`: exit 0.

## Disputed

None. The points under Disputed in round 01 were accepted by the person (decision, "Decided by the person").

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b71
Branch: b71-let-the-supervisor-see-preparation-done-by-hand
Fingerprint: HEAD d82dc1aa25c95c8141ed9cfeccfe46ebfbe2ed3b diff b860506ddb63 untracked e69de29bb2d1
Change: 3212c62b981fd6a08da50fb73beebda051bee3a5
