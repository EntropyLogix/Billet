# Audit: B68, round 02 (2)

## Verdict

changes needed

## Code state

blt-loop `Code:` line: "matches the handoff (HEAD 8d654dc2919d3bc49ba72813ac3263c24c5f9c7e diff 3c4941c9a765 untracked e69de29bb2d1)". The worktree `/config/workspace/Billet-b68` has changes in `loop/README.md`, `loop/bin/loop`, `loop/roles/supervisor.md` and `tests/cli.rs`, not committed, on base `8d654dc` (`git merge-base HEAD main`). The audit reads `git diff` against that base.

## Findings

### 2-1 (P3) No test that a designer or architect session that still runs does not let the contract audit start again

- Where: `loop/bin/loop:2695` (`elif ! session_running "$dir"; then` in `repeat_allowed`); `tests/cli.rs:11178` (`loop_session_starts_the_contract_auditor`).
- Problem: D3 says the contract audit starts again when a designer or architect session *ended* after the last contract audit session. The code checks this with `! session_running`, but no test covers it. Mutant M2 (below) changes the condition to `elif true; then`, so that running sessions also count, and all tests still pass. The handoff says this under "Disputed", but by the auditing rules a mutant the tests do not catch is a finding.
- Reproduce: in a copy of the worktree, change `loop/bin/loop:2695` to `elif true; then` and run `cargo test --locked -q --test cli -- contract_audit maker_of_each`. Result: `test result: ok. 3 passed`.
- Expected: a test in which a designer (or architect) session of round 00 still runs after the last contract audit session (for example, a fake session directory with `info` and no `exit`, like the round-01 case at `tests/cli.rs:11330`–`11345`), and `session start ID audit` is refused. With the mutant, the test fails.

### 2-2 (P3) "its last session" and "its own last session" in the README each have two possible meanings

- Where: `loop/README.md:160`–`165`.
- Problem: AGENTS.md says that text agents read must have one meaning. "The contract audit starts again when a designer or architect session ended after its last session": "its" can mean the contract audit or the designer or architect session. "The designer or the architect starts again when a contract audit session ended after its own last session": the nearest subject is "a contract audit session", so "its own" reads as the contract audit's own last session, which is not the rule. The rule in D3 and in `repeat_allowed` is "after the last session of the designer (or architect)".
- Reproduce: `sed -n 156,166p loop/README.md` in the worktree.
- Expected: each sentence names the session it means, for example "after the last contract audit session" and "after the last session of that designer or architect".

## Verified claims

Gates (commands run in `/config/workspace/Billet-b68`):
- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: exit 0 (lib 11 passed, cli 167 passed).

Decision items of round 01:
- D1: `tests/cli.rs` uses `claim_by("designer")` and then `starts("audit", ...)` asserting `Started: 00-contract-audit (`, and does the same for `claim_by("architect")`. Code `loop/bin/loop:2761`. Mutant M3 (`claimed:architect` removed from the case) → `contract_audit` test fails. Confirmed.
- D2: the test profile sets `audit.lead` to `claude, fable, xhigh` (`assert_ne!(unique, lone)`), and asserts `Started: 00-contract-audit (claude, fable, xhigh)`, the `status` mark `[claude, fable, xhigh]` and the `sessions.jsonl` fields. Code `loop/bin/loop:2789`–`2793`. Confirmed by reading the test and by a passing run. Mutant: none of my own; the developer's mutant `role_setting architect` is claimed, and the assertion lines are clear.
- D3: `repeat_allowed` (`loop/bin/loop:2688`–`2711`) and `session_start` (`2807`–`2817`) give the rule of option A. The test has every case of the D3 "Done when" list (allowed: after designer, after architect, open with `changes needed`, designer and architect after `changes needed`; refused: designer and architect twice, contract audit claimed by the contract auditor, designer and architect after `no findings`, open after `no findings`). Mutants:
  - M1: the reset of `since` on a session of the same key removed → test fails.
  - M4: open condition `!= "no findings"` in place of `= "changes needed"` → test fails.
  - M2: running sessions also count → not caught (finding 2-1).
  README text: present, but see finding 2-2.
- D4: `loop/bin/loop:802` (`dev`) and `2249`–`2252` (`status`) print `Contract audit decision:`; `Contract audit:` is only on the `contract-audit.md` line (`2277`). The test asserts both labels and `matches("\nContract audit:").count() == 1`. Mutant M5 (fixed `needed` in the `status` line) → test fails.
- D5: test note `preparation: designer not needed, architect needed: contract audit needed later` → `not decided`. Code `loop/bin/loop:847`–`855` reads only the text up to the first ":" after "preparation: ". Confirmed by reading the code and a passing test; the developer's mutant `choices=$1` is claimed. I made no own mutant: M5 already shows the test reads the value.
- D6: `${1#*preparation: }` takes the shortest prefix, so the text after the first "preparation: " is read; the test note with a second "preparation:" gives `needed`. Confirmed by reading the code and a passing test.
- D7(a): the test makes a fake ended session `round=01, role=designer` and asserts the refusal "already exists". The round check is `loop/bin/loop:2691`. Confirmed by reading the code and a passing test.
- D7(b): `loop_status_shows_the_maker_of_each_round` asserts `[claude, sonnet, medium]` for round 01 and `[codex, gpt-x, high]` for round 02; `made_by` selects `.round == $round` when a round is given. Confirmed by a passing test.

Contract points:
- Supervisor text (`loop/roles/supervisor.md`): the preparation note has the contract audit part; when the audit is needed and when not; step 2 runs it after the designer and the architect and before the developer (step 3); `no findings` → step 3; `changes needed` → the role that `Next:` names, then the audit again; after the second `changes needed` in a row it asks the person; contract audits do not count toward `--rounds`. The test checks four of these lines in the `work` output. Read: all are there.
- `--rounds`: `run_rounds` (`loop/bin/loop:2492`) counts `ROUNDS` (review rounds) only, and the limit check is only in the `dev` case of `session_start`. A contract audit does not change it. Confirmed by reading the code.
- `session start ID audit` in review starts the lead: test asserts `Started: 01-lead (`. On a claimed issue held by `dev` it is refused; on a proposal it is refused; `--extra` on an open issue is refused. Confirmed by the test.
- Real flow after `changes needed`: the contract auditor keeps the claim (`loop/roles/contract-audit.md:15`–`16`), `contract_gate` lets the designer and architect take it, the designer does not change `contract-audit.md`, so the architect can still start after the designer. Confirmed by reading the code.
- Docs: `loop/README.md` Supervisor part and the `flow` row for `work` (step 0d) are updated; the `flow` test (`tests/cli.rs:7721`) asserts the new row.
- Basic English: the new supervisor text and the `blt-loop` messages are short and clear; the two README sentences in finding 2-2 are not.

Points with no mutant of mine: D5, D6, D7 (text parse and status display with clear assertions, and the developer's claimed mutants), and the supervisor and README text (text, no mutant needed).

All mutants ran one at a time in a copy at `/config/workspace/Billet/tmp/b68-audit2-r02` with `cargo test --locked -q --test cli -- contract_audit maker_of_each`; the copy was compared with the original after each run and deleted at the end.

## Not verified

- A live `blt-loop work` run with a real agent that runs the contract audit, the rework of the contract and the second `changes needed` question. This needs a real agent session.
- A designer or architect session that started before the last contract audit session but ended after it: `repeat_allowed` uses start order, so it does not count. D3 says "ended after"; it is not clear if this case can happen in a supervised run, where sessions of these roles run one at a time. A test with two such fake sessions would show the behavior.
