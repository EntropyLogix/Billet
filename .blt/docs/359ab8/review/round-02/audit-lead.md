# Audit: B38, round 02 (lead)

## Verdict

changes needed

## Code state

The code state no longer matches the handoff fingerprint. The handoff records
HEAD `f49d7ff7518b14b4063d7342c23bedaa178f473e`, while `blt-crew status B38`
reports HEAD `0c71dbe9bd26ed1c473aba5166307f50c4ea72e4`. The intervening commit
adds the unrelated `.blt/open/5ab99d.md` and `AGENTS.md` changes. The handoff's
diff and untracked fingerprints are unchanged. I audited the current worktree.

## Findings

### lead-1 (P2) Developer same-session gate is not tested

- Where: `crew/roles/dev.md:14-18` and `tests/cli.rs:7474-7485`.
- Problem: The contract requires a contract update to be tied to a decision in the same developer session. The test checks the approval words but not the same-session condition.
- Reproduce: In a temporary copy, replace `If the person decides a contract change in this session,` with `If the person decides a contract change,` and run `cargo test crew_review_loop -- --exact`. The test passed.
- Expected: The test fails when the same-session condition is removed.

### lead-2 (P2) Lead approval gate is not tested

- Where: `crew/roles/lead.md:16-20` and `tests/cli.rs:7687-7698`.
- Problem: The lead prompt must show the exact replacement text and wait for the person's yes before `blt update`. The test does not assert these lead-specific words.
- Reproduce: In a temporary copy, remove `only after the person says yes. ` from the lead prompt and run `cargo test crew_review_loop -- --exact`. The test passed.
- Expected: The test fails when the lead's yes gate is removed.

### lead-3 (P2) Developer note author is not tested

- Where: `crew/roles/dev.md:17` and `tests/cli.rs:7474-7485`.
- Problem: The required note must identify the developer role with `--by dev`. The test only checks the generic `blt note` and approval text.
- Reproduce: In a temporary copy, remove `--by dev` from the developer note command and run `cargo test crew_review_loop -- --exact`. The test passed.
- Expected: The test fails when the note no longer identifies the developer role.

### lead-4 (P2) Developer changed-point limit is not tested

- Where: `crew/roles/dev.md:16` and `tests/cli.rs:7474-7485`.
- Problem: The contract limits updates to points covered by the person's decision. The developer prompt states this, but the test does not protect it.
- Reproduce: In a temporary copy, remove `Change only those points. ` from the developer prompt and run `cargo test crew_review_loop -- --exact`. The test passed.
- Expected: The test fails when the changed-point limit is removed.

### lead-5 (P2) Developer revise reason is not tested

- Where: `crew/roles/dev.md:19-23` and `tests/cli.rs:7474-7485`.
- Problem: The architect or designer handoff requires the role-specific `"<role> first: <one line>"` reason. The test checks only that `blt revise` appears.
- Reproduce: In a temporary copy, change both role-specific reasons to `"<role>: <one line>"` and run `cargo test crew_review_loop -- --exact`. The test passed.
- Expected: The test fails when the required role-specific revise reason is weakened.

### lead-6 (P2) Lead note author is not tested

- Where: `crew/roles/lead.md:19` and `tests/cli.rs:7694-7698`.
- Problem: The required note must identify the lead role with `--by lead`. The test checks only the generic approval-note wording.
- Reproduce: In a temporary copy, remove `--by lead` from the lead note command and run `cargo test crew_review_loop -- --exact`. The test passed.
- Expected: The test fails when the note no longer identifies the lead role.

### lead-7 (P2) Lead same-session gate is not tested

- Where: `crew/roles/lead.md:16` and `tests/cli.rs:7687-7698`.
- Problem: The lead's contract update permission must apply only when the person approves it in the same session. The test does not assert `in this session`.
- Reproduce: In a temporary copy, replace `If the person approves new contract text in this session,` with `If the person approves new contract text,` and run `cargo test crew_review_loop -- --exact`. The test passed.
- Expected: The test fails when the same-session condition is removed.

### lead-8 (P2) README contract-update rules are not tested

- Where: `crew/README.md:191-202` and `tests/cli.rs:7229-7252`.
- Problem: The handoff claims that the README keeps the full contract-change explanation. The flow test checks only the loop table and general status text.
- Reproduce: In a temporary copy, remove the contract-update paragraphs at `crew/README.md:191-202` and run `cargo test crew_review_loop -- --exact`. The test passed.
- Expected: A README test asserts the approval gate, changed-point limit, required note, revise handoff, status, and changed-point decision rules.

## Verified claims

- The current developer prompt has 337 words and the lead prompt has 246 words, both below the new limits checked by `tests/cli.rs:7219-7228`.
- `tests/cli.rs:7474-7485` protects the developer's exact replacement text, yes gate, generic approval note, `blt revise`, and `blt-crew status` wording.
- `tests/cli.rs:7687-7698` protects the lead's finished-report handling, changed-point naming, generic approval note, and accepted-verdict handoff.
- The lead changed-point mutant was killed by `cargo test crew_review_loop -- --exact`. The developer role-reason mutant was also killed by that test's existing status-flow assertions.
- The developer and lead prompts contain the complete contract rules at `crew/roles/dev.md:14-23` and `crew/roles/lead.md:12-23`. The README repeats the complete contract-update rules at `crew/README.md:191-202`.
- `cargo fmt --check` passed.
- `cargo clippy --all-targets --all-features -- -D warnings` passed.
- `cargo test --all-targets --all-features` passed with 11 unit tests and 112 CLI tests.
- No other auditor report had started when `blt-crew status B38` was run, so there were no other reports to use.

## Not verified

None.
