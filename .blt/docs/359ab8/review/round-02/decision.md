# Decision: B38, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Protect the developer same-session gate

- Change: Add a `tests/cli.rs` assertion for `If the person decides a contract change in this session` in the developer prompt.
- Where: `tests/cli.rs` beside the developer prompt assertions around lines 7474-7485.
- Done when: `cargo test crew_review_loop -- --exact` fails for the lead-1 mutant that removes `in this session` and passes for the unchanged prompt.

### D2 (P2) Protect the lead approval gate

- Change: Add assertions for the lead's exact replacement text and `only after the person says yes` instructions.
- Where: `tests/cli.rs` beside the lead prompt assertions around lines 7687-7698.
- Done when: `cargo test crew_review_loop -- --exact` fails for the lead-2 mutant that removes the lead yes gate.

### D3 (P2) Protect the developer note author

- Change: Assert that the developer contract-change note includes `blt note {{ID}} --by dev` and the approval sentence.
- Where: `tests/cli.rs` beside the developer prompt assertions.
- Done when: the lead-3 mutant that removes `--by dev` is killed by `cargo test crew_review_loop -- --exact`.

### D4 (P2) Protect the developer changed-point limit

- Change: Assert `Change only those points` in the developer prompt.
- Where: `tests/cli.rs` beside the developer prompt assertions.
- Done when: the lead-4 mutant that removes the changed-point limit is killed by `cargo test crew_review_loop -- --exact`.

### D5 (P2) Protect the role-specific revise reason

- Change: Assert both `architect first: <one line>` and `designer first: <one line>` in the developer prompt.
- Where: `tests/cli.rs` beside the developer prompt assertions.
- Done when: the lead-5 mutant that weakens both reasons is killed by `cargo test crew_review_loop -- --exact`.

### D6 (P2) Protect the lead note author

- Change: Assert that the lead contract-change note includes `blt note {{ID}} --by lead` and the approval sentence.
- Where: `tests/cli.rs` beside the lead prompt assertions.
- Done when: the lead-6 mutant that removes `--by lead` is killed by `cargo test crew_review_loop -- --exact`.

### D7 (P2) Protect the lead same-session gate

- Change: Assert `If the person approves new contract text in this session` in the lead prompt.
- Where: `tests/cli.rs` beside the lead prompt assertions.
- Done when: the lead-7 mutant that removes `in this session` is killed by `cargo test crew_review_loop -- --exact`.

### D8 (P2) Protect the README contract rules

- Change: Assert the README contract-update paragraphs cover the approval gate, changed-point limit, required role note, architect or designer revise handoff, status command, and changed-point decision.
- Where: `tests/cli.rs` in the README checks in `crew_review_loop`.
- Done when: the lead-8 mutant that removes `crew/README.md:191-202` is killed by `cargo test crew_review_loop -- --exact`.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All eight reproduced mutants are required test coverage for the approved contract. |

## Decided by the person

No contract or scope change was requested in this session. The changes above stay within the approved B38 test scope.

## Sources

- B38 contract from `blt show B38`.
- `.blt/docs/359ab8/review/round-02/handoff.md`.
- `.blt/docs/359ab8/review/round-01/decision.md` and `.blt/docs/359ab8/review/round-01/audit-lead.md`.
- `crew/roles/dev.md:14-23`, `crew/roles/lead.md:12-23`, and `crew/README.md:191-202`.
- `tests/cli.rs:7219-7228`, `tests/cli.rs:7474-7485`, and `tests/cli.rs:7687-7698`.
- `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, and `cargo test --all-targets --all-features`.
