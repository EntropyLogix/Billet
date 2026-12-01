# Audit: B39, round 04 (lead)

## Verdict

changes needed

## Code state

WARNING: CHANGED since the handoff.
  handoff: HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff bc7611f1e3d4 untracked 622f4c78e691
  now:     HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff 47cf9f7bd1eb untracked 622f4c78e691

The audit used the current worktree after this warning. The current tree also
contains unrelated archive changes. They change the flow prose that the B39
CLI test asserts.

## Findings

### lead-1 (P1) The required test gate fails in the current tree

- Where: `tests/cli.rs:7290-7298`, `crew/README.md:35-36`, command `cargo +1.89 test --locked`
- Problem: The full test command fails in `crew_review_loop`. The test requires the exact proposal status sentence, but the current flow has added archive-status text before that sentence. This is outside the B39 contract, but the required gate is not green.
- Reproduce: Run `cargo +1.89 test --locked`. It exits 101 with `flow lacks "\`blt-crew status ID\` shows a proposal's contract audit and verdict, when present"`.
- Expected: The full test suite exits 0. The person must decide whether to update the unrelated test and flow text before approval or handle that change separately.

## Verified claims

- Previous decision D1 is present. `tests/cli.rs:7293` requires the `0c` flow row. In a temporary copy with the unrelated flow wording restored, removing that row killed `cargo test --locked crew_review_loop -- --exact`.
- Previous decision D2 is present. `crew/roles/designer.md:11-13` and `crew/roles/architect.md:9-11` require reading `contract-audit.md` and answering every finding in the document and issue description. The corresponding assertions are in `tests/cli.rs:7343-7347` and `tests/cli.rs:7369-7373`.
- Contract point 1 is covered. A temporary mutant that bypassed proposal dispatch failed `crew_review_loop`.
- Contract point 2 is covered. A temporary mutant changing `ambiguous rules` to `ambiguous contracts` failed `crew_review_loop`.
- Contract point 3 is covered. A temporary mutant changing `- Expected:` to `- Result:` failed `crew_review_loop`.
- Contract point 4 is covered. A temporary mutant that omitted `contract-audit.md` for the architect failed `crew_review_loop`. The unmutated role code collects the report for both proposal roles at `crew/bin/crew:401-410`.
- Contract point 5 is covered. A temporary mutant removing the proposal report block from `status` failed `crew_review_loop`.
- Contract point 6 is covered by the explicit flow assertions in `tests/cli.rs:7289-7298`. A temporary mutant removing the `0c` row failed `crew_review_loop`.
- The contract-audit role creates and rewrites `.blt/docs/KEY/contract-audit.md` at `crew/bin/crew:732-754`, keeps the report out of its own `Read:` list, and exposes the report in later proposal roles through `collect`.
- `cargo fmt --all -- --check` passes.
- `cargo clippy --locked --all-targets -- -D warnings` passes.
- No other auditor reports existed when `blt-crew status B39` was run.

## Not verified

- The B39-specific `crew_review_loop` test passes in a temporary copy after restoring the unrelated archive wording in `crew/README.md`. It cannot pass in the current worktree until the finding above is resolved.
