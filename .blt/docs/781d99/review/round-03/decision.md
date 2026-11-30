# Decision: B32, round 03

## Verdict

changes needed

## Changes

### D1 (P2) Send the worktree repair hint to the linked worktree

- Change: the `Linked::Unlisted` text in `unusable_worktree` says, in Basic English, to run `git worktree repair` in this linked worktree (the worktree where blt gives the error), not in the main checkout. For example: "main checkout {} does not list linked worktree {}; run `git worktree repair` in this linked worktree; {never}". Round 02 D1 asked for "in the main checkout"; that was wrong. Probes in round 03: in the main checkout, `git worktree repair` without a path exits 0 and repairs nothing (`blt ready` in the moved worktree gives the same error); in the moved linked worktree it prints "repair: gitdir incorrect: …" and then `blt ready` exits 0. The same holds when `main/.git/worktrees/<id>/gitdir` points to a wrong path. The contract (item 2) now names this change of meaning.
- Where: `src/store.rs:327`; the test `linked_worktree_refusals_do_not_use_branch_registry` in `tests/cli.rs` (near `tests/cli.rs:536-548`, where the test already moves the linked worktree to `wt-moved`).
- Done when:
  1. the error text names the linked worktree as the place to run the command, and a test checks that part of the text;
  2. a test follows the hint: after the `Unlisted` error, it runs `git worktree repair` in the moved linked worktree, then `blt ready` (or another read command) there exits 0. Keep the main registry state of that test so the command really reads the main registry (if the test's own setup makes the run differ, say how in the handoff);
  3. these mutants fail `cargo test --locked --lib --test cli`: drop the place ("repair` in this linked worktree;" -> "repair`;"), and change it back to "in the main checkout".

### D2 (P3) Handoff for round 04

- Change: write the round 04 handoff in English through `blt-crew dev B32`, with all four README gates and their results, and the mutants you ran for D1.
- Where: `.blt/docs/781d99/review/round-04/handoff.md`.
- Done when: the handoff lists `cargo fmt --all -- --check`, `cargo test --locked --lib --test cli`, `cargo +1.89 test --locked`, `cargo clippy --locked --all-targets -- -D warnings` with results, and its fingerprint matches.

## Rejected points

| Point | Reason |
| --- | --- |
| No tests for D2.1-D2.4 of round 02 (mutants MD2a, MD2b, MD3, MD4a, MD4b survive) | The person decided in round 02 not to ask for tests for texts that had no test before. Do not add them. |
| lead-2 (the lead ran mutants in the shared tree for about one minute) | A mistake of the audit, not of the code. All files were restored and crew says the code matches the handoff. Nothing to do. |
| `.blt/open/1154ad.md` changed during the audit | Another issue, changed by another session. Not part of B32. Do not touch it. |

## Decided by the person

- lead-1: fix the hint in B32. The hint says to run `git worktree repair` in this linked worktree. A test shows that following the hint repairs the state (`blt ready` exit 0). The person added this exception to contract item 2 (`blt show B32`).
- From earlier rounds, still in force: keep the old AGENTS.md line; keep the work on `main` for this issue; do not touch B34's files in the same tree (`.blt/open/6433a1.md`, `.blt/docs/6433a1/`); no new tests for texts that had no test before.

## Sources

- `.blt/docs/781d99/review/round-03/audit-lead.md` (lead-1, lead-2). No other auditor reports were present when the lead decided (`blt-crew status B32` listed only the lead's report).
- `blt show B32` (contract, with the new exception in item 2), `.blt/docs/781d99/review/round-03/handoff.md`, `.blt/docs/781d99/review/round-02/decision.md` (D1-D4 checked as done).
