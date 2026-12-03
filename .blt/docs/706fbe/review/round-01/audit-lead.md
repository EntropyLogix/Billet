# Audit: B71, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B71` printed `Code: matches the handoff (HEAD d82dc1aa25c95c8141ed9cfeccfe46ebfbe2ed3b diff ad7e950512fd untracked e69de29bb2d1)`. I read the work as `git diff HEAD` in `/config/workspace/Billet-b71` (6 files changed, no new files). At the end, `blt-loop status B71` printed the same `Code:` line.

## Findings

### lead-1 (P2) No test for a later designer note alone in `Contract audit:`

- Where: `loop/bin/loop:330` (`contract_audit_state`, the `later` expression); test `tests/cli.rs:11609` (`loop_work_shows_preparation_done_by_hand`)
- Problem: The contract says "Tests cover the new header lines". The test checks `later note: architect` and `later notes: designer, architect`, but not `later note: designer`. A mutant that drops the designer-only case (`d ? ": designer" :`) passes the whole `cli` suite. With it, the header says `no later designer or architect note` after the designer changed the contract, so by the supervisor rule a `no findings` contract audit is "done" and the supervisor skips a needed contract audit.
- Reproduce: in a copy of the worktree, change `later = d && a ? "s: designer, architect" : d ? ": designer" : a ? ": architect" : ""` to `later = d && a ? "s: designer, architect" : a ? ": architect" : ""`; `cargo test --locked -q --test cli` gives `174 passed; 0 failed`. Probe (new repository, `blt` notes designer, contract-auditor `no findings`, designer again): the real code prints `Contract audit: no findings (contract-auditor ...); later note: designer`; the mutant prints `...; no later designer or architect note`.
- Expected: a test checks `later note: designer` when only a designer note is later than the contract-auditor note, and fails with the mutant.

## Verified claims

- Gates (commands I ran in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked -q --all-targets -- -D warnings` no output, exit 0; `cargo test --locked -q` lib 11 passed, cli 174 passed, 0 failed; `sh -n loop/bin/loop` exit 0.
- `work` header (`loop/bin/loop:3201`-`3212`, read): `Designer:`, `Architect:`, `Contract audit:` after `Running sessions:`, before `Preparation:` and the rules. Probe output above shows the lines. Mutants:
  - L1, `Designer:` printed from `$ARCHITECT`: not caught by `loop_work_shows_preparation_done_by_hand` (`1 passed`). This confirms 2-1.
  - L3, designer-only later note dropped: not caught. See lead-1.
- `Next:` after `changes needed` (`contract_changes_next`, `contract_authors`, `finding_owners`, read). Mutant L4, `- Owner: designer` lines not seen: caught (`173 passed; 1 failed`).
- `prepared_for` `done by hand`: mutant L2 (prints `not reviewed, not asked`) passes the whole `cli` suite (`174 passed`). This confirms 2-3. The handoff row that names `tests/cli.rs:11579` for the `dev` header is not true for `prepared_for`.
- README line 361 is 113 characters (`awk 'length > 100 && !/^\|/'` prints `361: 113`). This confirms 2-4.
- Supervisor step 1 and step 2 (`loop/roles/supervisor.md`, read in the diff): with both notes, a hand-run `changes needed` and `- Owner: architect` only, the rule "unless `Contract audit:` says `changes needed` and has no later note of that role" lets the designer run again, but `Next:` names only the architect. With no designer or architect note, step 1 has no rule that sends the supervisor to the person. This confirms 2-2. I give it P2: the contract says "The supervisor runs the roles that `Next:` names".
- `Contract by:`, the `Owner:` rule and the template field: text, read and checked by the tests; no mutant.
- Disputed points of the handoff (read in code): `Contract audit:` only in the `work` header; both notes and no `Owner:` names both roles, designer first; report without a contract-auditor note says `the order is not known`; step 1 also for an issue claimed by the designer, the architect or the contract auditor; `done by hand` in `prepared_for` and `prepared_audit`. Each is in the code as the handoff says. These go to the person as scope points.
- Contract audit running (report reset to the template verdict): probe prints `Contract audit: in progress (contract-auditor <old time>); ...`. The supervisor rule "A contract audit that ran and is not done is needed" gives a correct decision, and `Running sessions:` names the running session. Not a finding.

## Not verified

- That a supervisor agent acts on the step 1 rules (Done when 1 to 4). Only the text and the header lines are checked. A supervised run on a test issue in each of the four states would confirm it.
