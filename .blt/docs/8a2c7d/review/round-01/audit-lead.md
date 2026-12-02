# Audit: B68, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B68`: "matches the handoff (HEAD 8d654dc… diff ea3fdb188a19 untracked e69de29bb2d1)"; the same at the end (`loop/bin/loop status B68` from the worktree). I read the work as `git diff HEAD` in `/config/workspace/Billet-b68` (`loop/README.md`, `loop/bin/loop`, `loop/roles/supervisor.md`, `tests/cli.rs`); `git status --short` shows only these four files, before and after.

## Findings

### lead-1 (P2) After the second `changes needed` the supervisor cannot run the contract audit again

- Where: `loop/bin/loop:2780`–`2794` (repeat rule in `session_start`); `tests/cli.rs:11243`–`11247`; `loop/roles/supervisor.md` step 2.
- Problem: the contract says that after the second `changes needed` in a row the supervisor asks the person what to do. A likely answer is: "I changed the contract (and ran `blt unclaim`, as `Next:` says); audit it again". The new rule refuses a contract audit session when the last session of the round is a contract audit, so `session start ID audit` prints "already exists" and the supervisor cannot do what the person asked. The same holds after the first `changes needed` when the person changes the contract by hand, the third choice of `Next:` (`loop/bin/loop:260`). The contract names no repeat rule (handoff "Disputed"), so the rule needs a decision of the person.
- Reproduce: read `tests/cli.rs:11243`–`11247`: contract audit, designer, contract audit, then `session start ID audit` is refused with "a session of contract-audit in round 00 of"; the test passes (`cargo test --locked`, exit 0). No designer or architect session can come between when the person changes the contract by hand.
- Expected: the rule the person chooses (see `decision.md`), in the contract, the code, the README and a test.

### lead-2 (P3) `prepared_audit` reads the decision from the last "preparation: " in the note

- Where: `loop/bin/loop:848` (`sed -E 's/^.*preparation: ([^:]*).*$/\1/'`).
- Problem: `.*` is greedy, so when the reason also has "preparation: ", the reason is read as the decision. The supervisor writes the reason in free text.
- Reproduce (probe with `loop/bin/loop` of the worktree in a new repository): `blt note B1 --by supervisor "preparation: designer needed, architect needed, contract audit needed: the old preparation: said contract audit not needed"`, then `loop status B1` prints `Contract audit: not needed`.
- Expected: the decision is read from the text between the first "preparation: " and the next ":"; the probe shows `needed`, and a test has this case.

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0 (lib 11, cli 166 passed).
- Supervisor text (`loop/roles/supervisor.md` diff, read): note format with `contract audit <needed|not needed>`, when it is needed and when not, step 2 after designer and architect and before the developer, `no findings` → step 3, `changes needed` → the role `Next:` names, then the contract audit again, ask after the second `changes needed` in a row, not counted toward `--rounds`; rework now goes to step 3. Text point; no mutant.
- `session start ID audit` (`loop/bin/loop:2729`–`2747`, read): the same states as `blt-loop audit ID` by hand (`loop/bin/loop:3193`–`3196`), with `contract_gate "contract auditor"`; `--extra` outside review refused; review → lead. Mutant: removing the `claimed:*` refusal (contract auditor would start on an issue claimed by `dev`) is caught by `loop_session_starts_the_contract_auditor` (panic at `tests/cli.rs:7459`). Audit 2 mutants M1 and M2 survived: findings 2-1 and 2-2, which I accept.
- Developer only after `no findings`: `loop/roles/contract-audit.md` step 4 keeps the claim on `changes needed`, and `open_next` (`loop/bin/loop:258`–`261`) then names the designer or the architect, not `dev`. Read; unchanged code, no mutant.
- `--rounds`: `ROUNDS` does not change for a contract audit session (round `00`, `loop/bin/loop:2730`). Read.
- `status` and `dev` show the decision: probe (above) shows `Contract audit: needed` on its own line in `status`; the test `loop_shows_the_contract_audit_decision` passes. Probe confirms finding 2-3: in `status` two lines start with `Contract audit:` (the decision and `.../contract-audit.md [by hand]`).
- `status` mark next to `contract-audit.md`: probe prints `[by hand]` after a hand run; `tests/cli.rs:11225` asserts the session mark.
- Docs: `loop/README.md` diff read (Supervisor part, `session start`, status mark, `all` row printed by `flow`). The text is Basic English; I found no word with two meanings except the label in 2-3.

## Not verified

- A live `work` run with a real agent (the supervisor follows step 2 and asks after the second `changes needed`): needs a real supervisor session.
- More than 99 sessions in one run: `session_dirs` lists `100` before `11`, so `last` in the repeat rule may be wrong. A test with 100 session directories would confirm it.
