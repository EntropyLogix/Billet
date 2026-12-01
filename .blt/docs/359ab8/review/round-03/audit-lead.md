# Audit: B38, round 03 (lead)

## Verdict

changes needed

## Code state

`blt-crew status B38` reports a changed code state:

`handoff: HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff b74c0f7daf05 untracked 625834dc505e`

`now:     HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff 168bf9cf7e72 untracked 625834dc505e`

The audit uses the current worktree as instructed.

## Findings

### lead-1 (P2) Developer contract-note author is not protected

- Where: `crew/roles/dev.md:17,22` and `tests/cli.rs:7535`.
- Problem: The contract-change note must identify the developer with `--by dev`. The test only searches for `blt note {id} --by dev`. If `--by dev` is removed from the contract-change note at line 17, the separate architect or designer handoff note at line 22 still satisfies that search.
- Reproduce: In a temporary copy, remove `--by dev` only from the contract-change note in `crew/roles/dev.md:17`. Align the existing `tests/cli.rs:7294` flow expectation with the current README text, then run `cargo test crew_review_loop -- --exact`. The test passes for this mutant.
- Expected: The test fails when the author is removed from the contract-change note while the architect or designer handoff note remains.

### lead-2 (P1) Review-loop regression test fails

- Where: `tests/cli.rs:7298` and `crew/README.md:33`.
- Problem: The handoff claims `cargo test crew_review_loop -- --exact` passed, but the current test exits 101. Its flow assertion expects `` `blt-crew status ID` shows a proposal's contract audit and verdict, when present ``, while the current README flow text says `It shows a proposal's contract audit and verdict, when present` after the archived-issue sentence.
- Reproduce: Run `cargo test crew_review_loop -- --exact` in the current worktree. It fails at `tests/cli.rs:7298`. The full `cargo test --all-targets --all-features` run also fails this test, with 112 CLI tests and 11 unit tests passing.
- Expected: `crew_review_loop` and the full test suite pass with the README flow contract and its assertion aligned.

## Verified claims

- The developer prompt contains the same-session gate, replacement-text gate, approval gate, changed-point limit, both role-specific revise reasons, status handoff, and both note forms at `crew/roles/dev.md:14-23`.
- The lead prompt contains the same-session gate, replacement-text gate, approval gate, changed-point limit, lead note, accepted handoff, and status handoff at `crew/roles/lead.md:5-25`.
- The README contains the contract-update rules at `crew/README.md:192-203`.
- Mutants for the developer same-session gate, lead approval gate, developer changed-point limit, both role-specific revise reasons, lead note author, lead same-session gate, and README contract rules all failed `cargo test crew_review_loop -- --exact` in a temporary copy with the pre-existing flow assertion aligned to the current README. The developer contract-note author mutant passed, and is `lead-1`.
- `cargo fmt --check` passed.
- `cargo clippy --all-targets --all-features -- -D warnings` passed.
- No other auditor report had started when `blt-crew status B38` was run, so no other report was available to use.

## Not verified

None.
