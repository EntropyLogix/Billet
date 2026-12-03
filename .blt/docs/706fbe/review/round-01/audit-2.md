# Audit: B71, round 01 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B71 --extra 2` printed `Code: matches the handoff (HEAD d82dc1aa25c95c8141ed9cfeccfe46ebfbe2ed3b diff ad7e950512fd untracked e69de29bb2d1)`. I read the work as `git diff HEAD` in `/config/workspace/Billet-b71` (6 files changed, no new files). At the end, `git status --short` shows the same 6 files.

## Findings

### 2-1 (P2) The test does not check that `Designer:` in the `work` header comes from the designer note

- Where: `tests/cli.rs:11604` (`loop_work_shows_preparation_done_by_hand`); code `loop/bin/loop:3202`
- Problem: The contract says "Tests cover the new header lines". The test checks `Designer: not reviewed` only when there is no note at all, and `Designer: reviewed (B.. ` only after both notes exist. After the architect note, and before the designer note, it does not check `Designer: not reviewed`. It never checks the designer note text. A mutant that prints the `Designer:` line from `$ARCHITECT` (`if [ -n "$ARCHITECT" ]; then printf 'Designer: reviewed (%s)\n' "$ARCHITECT"`) passes the test.
- Reproduce: in a copy of the worktree, make that change in `role_work`, then run `cargo test --locked -q --test cli loop_work_shows_preparation_done_by_hand`. Result: `1 passed; 0 failed`.
- Expected: the test fails when the `Designer:` line does not come from the designer note. For example, check `Designer: not reviewed` when only the architect has a note, and check the designer note text (`design ready: views`).

### 2-2 (P3) A hand-run `changes needed` makes the supervisor run a role that `Next:` does not name

- Where: `loop/roles/supervisor.md:40`-`42` (step 1) and `loop/roles/supervisor.md:56`-`58` (step 2); `loop/bin/loop:286` (`contract_changes_next`)
- Problem: The contract says "The supervisor runs the roles that `Next:` names". When the designer and the architect both have a note and a hand-run contract audit says `changes needed` with `- Owner: architect` only, `Next:` names only the architect. But in step 1, the rule "A designer or architect with `reviewed` is done. Do not run it again, unless `Contract audit:` says `changes needed` and has no later note of that role" says that the designer is not done, so the supervisor runs the designer again. The same thing happens in step 1 when no role wrote the contract: no rule sends the supervisor to the person. Step 2 runs the contract audit again on a contract that did not change. Only after that does `Next:` say "change the contract by hand". Step 1 follows the wording of the contract's own preparation rule, so the two parts of the contract do not agree. The lead decides which one wins.
- Reproduce (probe, `blt-loop` from the worktree, new repository in the project's `tmp/`, `CLAUDECODE=1`): `blt add "Both writers"` (B1); `blt note B1 --by designer "design ready: views"`; `blt note B1 --by architect "contract ready: split"`; `blt-loop audit B1` (prints `Contract by: designer, architect`); write `contract-audit.md` with `changes needed` and one finding with `- Owner: architect`; `blt note B1 --by contract-auditor "contract audit: changes needed"`. `blt-loop status B1` prints `Next: blt-loop architect B1 (the owner of the findings)`. `blt-loop work B1` prints `Designer: reviewed (...)`, `Architect: reviewed (...)` and `Contract audit: changes needed (contract-auditor ...); no later designer or architect note`. Under the step 1 rule, both the designer and the architect are not done.
- Expected: when a hand-run contract audit says `changes needed` and no role note is later than it, step 1 runs only the roles that `Next:` names, or asks the person when `Next:` says to change the contract by hand. Otherwise the contract is changed so that its two rules agree.

### 2-3 (P3) The handoff says a test checks the `dev` header `done by hand` lines, but no test does

- Where: `loop/bin/loop:891` (`prepared_for`); handoff, row "Note records what was done by hand" (`tests/cli.rs:11579`)
- Problem: The handoff says "`done by hand` shown by `status` and `dev` (`tests/cli.rs:11579`)". That test checks only the `Contract audit decision:` line. A mutant that makes `prepared_for` print `not reviewed, not asked` for `architect done by hand` passes the whole `cli` suite. With that mutant, the `dev` header shows `Architect: not reviewed, not asked (supervisor ...)` for the note form that the contract gives.
- Reproduce: in a copy of the worktree, change `*"$1 done by hand"*) printf 'done by hand' ;;` to print `not reviewed, not asked`, then run `cargo test --locked -q --test cli`. Result: `174 passed; 0 failed`.
- Expected: a test checks `Architect: done by hand (supervisor ` (or the designer form) in the `dev` header when the preparation note says `architect done by hand` and there is no architect note.

### 2-4 (P3) A README line is not wrapped

- Where: `loop/README.md:361`
- Problem: The line is 113 characters long (`out is to change the contract by hand and run `blt unclaim ID`. The architect and designer answer its findings in`). The lines around it are wrapped at about 75 characters. The other long lines in the diff are commands or table rows.
- Reproduce: `awk 'length > 100 && !/^\|/ {print FNR": "length}' loop/README.md` prints `361: 113` (and `62: 105`, which is a command line).
- Expected: the paragraph is wrapped like the lines around it.

## Verified claims

- Gates (commands I ran in the worktree): `cargo fmt --check` gave exit 0. `cargo clippy --locked -q --all-targets -- -D warnings` gave no output and exit 0. `cargo test --locked -q` gave lib 11 passed and cli 174 passed, 0 failed. `sh -n loop/bin/loop` gave exit 0.
- `work` header (`loop/bin/loop:3201`-`3212`, read): `Designer:`, `Architect:` and `Contract audit:` come after `Running sessions:`, before `Preparation:`, `Loop mode:` and the rules. The probe in 2-2 shows them. Mutants:
  - Not resetting the later-note flags at the contract-auditor note (M1): caught by `loop_work_shows_preparation_done_by_hand`.
  - Not seeing a later architect note (M3): caught.
  - Never reporting both later notes (M11): caught.
  - `Designer:` taken from the architect note (M8): not caught, see 2-1.
- `Next:` after `changes needed` (`contract_changes_next`, `contract_authors`, `finding_owners`, read): only designer gives the designer, only architect gives the architect, both give the owners with the designer first, and no note gives the change by hand. The probe in 2-2 printed `Next: blt-loop architect B1 (the owner of the findings)`. Mutants, all caught by `loop_contract_audit_next_names_the_contract_writers`:
  - Owners read from the whole file, not only `## Findings` (M2).
  - The architect owner case printing the designer (M4).
  - `contract_authors` not seeing the architect note (M5).
  - `Contract by: the person` changed to `designer` (M9).
  - No-note case naming the designer (M10).
- `Contract by:` header line and the `Owner:` rule in `loop/roles/contract-audit.md`, template field `- Owner: designer | architect`: read, and checked by the tests (`tests/cli.rs:8015`, the new test). These are text, so no mutant.
- `prepared_audit` `done by hand` (`status` and `dev`): the mutant that prints `not decided` (M7) is caught by `loop_shows_the_contract_audit_decision`. For `prepared_for`, see 2-3.
- Supervisor rules (Done when 1 to 4): the rendered text in `loop/roles/supervisor.md` gives the correct decision for each case. Done when 1: architect `reviewed`, no contract audit, so the architect is done. Done when 2: `changes needed` with no later architect note, so the architect is not done and the contract audit is needed. Done when 3: `later note: architect`, so the architect is done and the contract audit "ran and is not done", so it is needed. Done when 4: `no findings`, no later note, so the contract audit is done. The tests check that the text is there. These are prose, so no mutant.
- I read `session_start` and `repeat_allowed` (`loop/bin/loop:2732`, `:2764`). In a new run, `session start ID architect` works on an issue claimed by the contract auditor: `contract_gate` accepts `contract-auditor`, and `contract_claim` takes the claim over. After that, the contract audit can start. So Done when 2 can happen. I did not run it as a supervised run.
- README Supervisor part, contract audit part and the `Next:` table: read in the diff. They match the code. Old `Next:` texts are gone: `grep` for `change the contract by hand` finds only the new places.

## Not verified

- That an agent in the supervisor role acts on the step 1 rules as written (Done when 1 to 4). The handoff says the same. Confirm with a supervised run on a test issue in each of the four states.
- `Contract audit:` while a contract auditor runs (the report is reset to `in progress` and an older contract-auditor note exists): by reading, the line shows `in progress (contract-auditor <old time>)`. I did not run it. A probe with an older note and a reset report would confirm what the supervisor sees.
