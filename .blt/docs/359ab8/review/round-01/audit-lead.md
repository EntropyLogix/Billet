# Audit: B38, round 01 (lead)

## Verdict

changes needed

## Code state

The code matches the handoff fingerprint. The handoff records worktree `/config/workspace/Billet-b38` on branch `b38-let-crew-roles-act-on-contract-decisions`.

## Findings

### lead-1 (P3) Role prompts repeat the new rules and are too long

- Where: `crew/roles/dev.md:15-42`, `crew/roles/lead.md:27-45`, and `crew/README.md:190-208`.
- Problem: the new contract-change rules are repeated in the README, the developer prompt, and the lead prompt. The developer prompt grows by about 190 words and the lead prompt by about 120 words. The added text is clear, but it does not meet the session requirement to keep agent prompts as short as possible while staying clear and exact.
- Reproduce: compare each file with its parent version using `git diff --numstat` and count words. The current role files add about 310 words together. The test checks the full text but does not check for duplicated or excessive prompt text.
- Expected: shorten the role prompts and remove repeated wording. Keep the approval gate, the changed-point limit, the required note, the revise command, and the `Next:` rule. Keep longer explanation in `crew/README.md` when needed.

## Verified claims

- The developer prompt says to show every changed point and wait for the person's yes before `blt update`. The assertion in `tests/cli.rs:7857-7866` passed.
- The developer prompt says to unclaim, revise, note, and show the next role for architect or designer work. The assertions in `tests/cli.rs:7867-7871` and the status flow in `tests/cli.rs:7874-7926` passed.
- `first_role` keeps the requested role until a matching ready note is at or after the last revise. The architect and designer status checks in `tests/cli.rs:7883-7926` passed. A mutant that removed role output failed this test.
- The lead prompt allows a person-approved contract update and requires changed points in the decision. The assertions in `tests/cli.rs:7938-7957` passed. Mutants that removed the permission, note rule, or changed-point rule failed the test.
- The shared rule allows only commands named by the role as exceptions. The assertion in `tests/cli.rs:7848-7852` passed. A mutant that removed the exception wording failed the test.
- The full gates passed in the developer worktree. `cargo fmt --check` passed. `cargo clippy --all-targets --all-features -- -D warnings` passed. `cargo test --all-targets --all-features` passed with 113 tests.
- Mutation checks passed in a temporary copy. Mutants for the lead permission, developer approval gate, note rule, changed-point rule, role selection, revise rule, and shared exception rule were all killed by `crew_roles_act_on_the_person_s_contract_decisions`.
- B40 is a separate issue for the inaccurate refusal and recovery hint when an audit starts before review. It is outside this audit.

## Not verified

No other unverified contract claim remains.
