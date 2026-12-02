# Audit: B68, round 01 (2)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B68 --extra 2`: "matches the handoff (HEAD 8d654dc… diff ea3fdb188a19 untracked e69de29bb2d1)". I read the work as `git diff HEAD` in `/config/workspace/Billet-b68` (`loop/README.md`, `loop/bin/loop`, `loop/roles/supervisor.md`, `tests/cli.rs`). `git status --short` at the end shows the same four files.

## Findings

### 2-1 (P2) No test for `session start ID audit` on an issue claimed by the designer or the architect

- Where: `loop/bin/loop:2735`; test `tests/cli.rs:11173` `loop_session_starts_the_contract_auditor`.
- Problem: the contract names this case ("claimed by the designer, the architect or the contract auditor"), and "Tests cover the new `session start` cases". The test covers only `open` and `claimed:contract-auditor`. A mutant that removes `claimed:designer | claimed:architect` from the case at `loop/bin/loop:2735` passes the test; with it, the supervisor is refused "is claimed: complete the developer handoff before audit." after a designer or architect that keeps its claim.
- Reproduce: in a copy, delete `claimed:designer | claimed:architect | ` from `loop/bin/loop:2735`; `cargo test --locked --test cli loop_session_starts_the_contract_auditor` passes. By probe (unchanged code): `blt claim ID --by designer`, then `blt-loop session start ID audit` prints `Started: 00-contract-audit (claude, opus, max)`, so the code is right; only the test is missing.
- Expected: a test starts the contract auditor with `session start ID audit` on an issue claimed by `designer` and on one claimed by `architect`.

### 2-2 (P2) The test cannot tell the `audit.lead` entry from the `architect` entry

- Where: `loop/bin/loop:2763` (`setting=$(role_setting lead)`); test `tests/cli.rs:11201`; profile `profile_json` at `tests/cli.rs:10562`.
- Problem: in the `lone` profile, `architect` and `audit.lead` are both `claude, opus, max`. The assertion `Started: 00-contract-audit (claude, opus, max)` passes when the contract auditor uses the architect's entry. The contract point "The contract auditor uses the `audit.lead` entry of the profile" is not checked.
- Reproduce: in a copy, change `loop/bin/loop:2763` to `setting=$(role_setting architect)`; `cargo test --locked --test cli loop_session_starts_the_contract_auditor` passes.
- Expected: the test uses a profile where `audit.lead` differs from every other role (agent, model or effort), and asserts the `audit.lead` values in `Started:`, `sessions.jsonl` and the `status` mark.

### 2-3 (P3) `status` prints two lines named `Contract audit:` with different meanings

- Where: `loop/bin/loop:2250` and `loop/bin/loop:2276`.
- Problem: on an open issue with a preparation note and a `contract-audit.md`, `status` prints the decision and the report under the same label. The person's note on B68 says that text for agents must have one meaning. Probe output (unchanged code):
  ```
  Preparation: supervisor 2026-12-02 17:35:39: preparation: designer needed, architect needed, contract audit needed: large
  Contract audit: needed
  Contract audit: .blt/docs/4e4f53/contract-audit.md [claude, opus, max]
    verdict: in progress
  ```
- Reproduce: open issue; `blt note ID --by supervisor "preparation: designer needed, architect needed, contract audit needed: large"`; `blt-loop audit ID`; `blt-loop status ID`.
- Expected: the decision line has its own label, different from the report line (for example a label that says it is the decision of the preparation), so each label has one meaning.

### 2-4 (P3) The test of the decision does not check that only the decision part is read

- Where: `loop/bin/loop:848` (`prepared_audit`); test `tests/cli.rs:11285`.
- Problem: the test note puts "contract audit needed" in the reason, but its decision part has "contract audit not needed", which matches first in any case. A mutant that reads the whole note (`choices=$1`) passes. With that mutant an old note such as `preparation: designer not needed, architect needed: contract audit needed later` shows `needed` and not `not decided`.
- Reproduce: in a copy, change `loop/bin/loop:848` to `choices=$1`; `cargo test --locked --test cli loop_shows_the_contract_audit_decision` passes.
- Expected: a test case whose decision part has no contract audit decision and whose reason has "contract audit needed" shows `not decided` in `status` and `dev`.

### 2-5 (P3) The new repeat rule allows the designer and the architect to run again without a contract audit

- Where: `loop/bin/loop:2780`–`2794`; `loop/README.md:159`–`161`.
- Problem: a designer or architect session may start again when the last session of the round is of any other role. So designer, architect, designer, architect, … all start in round 00 with no contract audit between them. Before this change a second `00-designer` was refused, and `loop/README.md:146`–`148` says that after the supervisor dies `work` "starts no second one". The contract needs a repeat only after a contract audit with `changes needed` (designer or architect again), and of the contract audit only after the designer or the architect.
- Reproduce (probe, unchanged code): `work ID --profile lone`, then `session start ID designer`, `architect`, `designer`, `architect`, `designer`, each followed by `session wait`; every start prints `Started: 00-…`.
- Expected: a designer or architect session starts again in a round only after a contract audit session of that round ended; a contract audit starts again only after a designer or architect session. Other repeats are refused with "already exists", and the README text says this rule.

### 2-6 (P3) Two changed conditions have no test that catches their loss

- Where: `loop/bin/loop:2781` (`[ "$(value "$dir/info" round)" = "$round" ] && last=…`) and `loop/bin/loop:3149` (`$round == "" or .round == $round` in `made_by`).
- Problem: without the round check at 2781, `last` is the role of the last session in any round; then, for example, after `01-dev` starts, a second `00-designer` is allowed. Without the round check in `made_by`, `status` shows for a round document the agent of the latest session of that role in any round. Both mutants pass the tests.
- Reproduce: in a copy, (a) change 2781 to `last=$(value "$dir/info" role)` and run `loop_session_starts_the_contract_auditor`; (b) change 3149 to `select(.role == $role)` and run `loop_status_names_the_agent_of_each_document`, `loop_review_loop`, `loop_session_starts_the_contract_auditor`. All pass.
- Expected: tests where (a) a session of another round is the last one, and (b) two rounds of the same role have different agent, model or effort in `sessions.jsonl`, and `status` shows each round's own values.

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked`: lib 11 passed, cli 166 passed, exit 0.
- Supervisor text (`loop/roles/supervisor.md`, read): preparation note format with `contract audit <needed|not needed>`, the rule when it is needed and when not, step 2 after designer/architect and before the developer, `no findings` → step 3, `changes needed` → the role `Next:` names then the contract audit again, ask after the second `changes needed` in a row, not counted toward `--rounds`. Asserted in part at `tests/cli.rs:11186`–`11190`. Text point; no mutant.
- Developer only after `no findings` (code): `loop/roles/contract-audit.md` step 4 keeps the claim on `changes needed`; `contract_gate`/`role_dev` behavior unchanged. Read; no new code, so no mutant.
- `--rounds`: `run_rounds` (`loop/bin/loop:2491`) uses `ROUNDS - base`; the contract audit session does not change `ROUNDS`. Read.
- `session start ID audit`: open → `00-contract-audit`, call `/blt-loop audit ID` (`tests/cli.rs:11201`, `11210`); claimed by contract auditor after a designer → starts again (`11238`); claimed by dev → refused (`11254`); review → `01-lead` (`11259`); proposed → refused (`11271`); `--extra` outside review → refused (`11197`). Probe: claimed by designer → `Started: 00-contract-audit`. Mutants: M3 (repeat guard always allows) caught; M7 (drop `--extra` refusal) caught; M1 survived (2-1).
- `audit.lead` entry: mutant M2 survived (2-2). Code at `loop/bin/loop:2763` read and correct.
- `sessions.jsonl` line with `role: contract-audit`, round `00` (`tests/cli.rs:11231`). Test passes.
- `status` mark next to `contract-audit.md` (`tests/cli.rs:11225`, `tests/cli.rs:8004` `[by hand]`); probe output above. Mutant on the `made_by` round filter survived (2-6).
- `dev` and `status` show the decision (`tests/cli.rs:11277`): passes. Mutant "swap the two case lines" is equivalent ("contract audit not needed" does not contain "contract audit needed"), so not counted. Mutant `choices=$1` survived (2-4).
- Docs: `loop/README.md` Supervisor part and `session start` text updated (diff read). `flow` from the worktree (`loop/bin/loop flow`) prints the new `all` row; asserted at `tests/cli.rs:7721`. Text point; no mutant.
- Handoff "Disputed": `Next:` after `changes needed` names both roles (`open_next`, `loop/bin/loop:257`), and the supervisor text says which to run; read, agree it fits the contract. The repeat rule: see 2-5.

## Not verified

- A live `work` run with a real agent (supervisor follows step 2, asks after the second `changes needed`): needs a real supervisor session; the tests use a fake agent.
- Session directories past `99` (`new_session_dir`, `%02d`): the glob order of `100` before `11` could make `last` wrong in the new repeat rule. Would be confirmed by a test with more than 99 sessions; not tried.
